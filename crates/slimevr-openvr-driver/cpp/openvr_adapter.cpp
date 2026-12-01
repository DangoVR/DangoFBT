#include "driver_ffi.h"

#include <openvr_driver.h>

#include <array>
#include <atomic>
#include <cstring>
#include <memory>
#include <mutex>
#include <string>
#include <unordered_map>

namespace {

constexpr const char* kDriverId = "slimevr_rust";
constexpr const char* kSettingsSection = "driver_slimevr_rust";
constexpr const char* kManufacturer = "SlimeVR-Rust";
constexpr const char* kModelNumber = "SlimeVR-Rust Virtual Tracker";
constexpr const char* kRenderModel = "{slimevr_rust}/rendermodels/virtual_tracker";
constexpr const char* kInputProfile = "{slimevr_rust}/input/slimevr_rust_tracker_profile.json";
constexpr const char* kViveInputProfile = "{htc}/input/vive_tracker_profile.json";

vr::DriverPose_t to_openvr_pose(const CDriverPose& src) {
    vr::DriverPose_t dst{};
    dst.poseTimeOffset = src.pose_time_offset;
    dst.qWorldFromDriverRotation.w = src.world_from_driver_rot_wxyz[0];
    dst.qWorldFromDriverRotation.x = src.world_from_driver_rot_wxyz[1];
    dst.qWorldFromDriverRotation.y = src.world_from_driver_rot_wxyz[2];
    dst.qWorldFromDriverRotation.z = src.world_from_driver_rot_wxyz[3];
    dst.vecWorldFromDriverTranslation[0] = src.world_from_driver_pos[0];
    dst.vecWorldFromDriverTranslation[1] = src.world_from_driver_pos[1];
    dst.vecWorldFromDriverTranslation[2] = src.world_from_driver_pos[2];
    dst.qDriverFromHeadRotation.w = 1.0;
    dst.vecPosition[0] = src.pos[0];
    dst.vecPosition[1] = src.pos[1];
    dst.vecPosition[2] = src.pos[2];
    dst.vecVelocity[0] = src.vel[0];
    dst.vecVelocity[1] = src.vel[1];
    dst.vecVelocity[2] = src.vel[2];
    dst.qRotation.w = src.rot_wxyz[0];
    dst.qRotation.x = src.rot_wxyz[1];
    dst.qRotation.y = src.rot_wxyz[2];
    dst.qRotation.z = src.rot_wxyz[3];
    dst.vecAngularVelocity[0] = src.ang_vel[0];
    dst.vecAngularVelocity[1] = src.ang_vel[1];
    dst.vecAngularVelocity[2] = src.ang_vel[2];
    dst.result = static_cast<vr::ETrackingResult>(src.tracking_result);
    dst.poseIsValid = src.pose_is_valid != 0;
    dst.willDriftInYaw = src.will_drift_in_yaw != 0;
    dst.shouldApplyHeadModel = src.should_apply_head_model != 0;
    dst.deviceIsConnected = src.device_is_connected != 0;
    return dst;
}

class VirtualTrackerDevice final : public vr::ITrackedDeviceServerDriver {
public:
    VirtualTrackerDevice(uint8_t body_part, SlimeVrDriverRuntime* runtime)
        : body_part_(body_part), runtime_(runtime) {}

    vr::TrackedDeviceIndex_t object_id() const {
        return object_id_.load(std::memory_order_acquire);
    }

    vr::EVRInitError Activate(uint32_t unObjectId) override {
        object_id_.store(unObjectId, std::memory_order_release);

        auto* props = vr::VRProperties();
        if (props != nullptr) {
            const vr::PropertyContainerHandle_t container =
                props->TrackedDeviceToPropertyContainer(unObjectId);
            props->SetStringProperty(container, vr::Prop_ManufacturerName_String, kManufacturer);
            props->SetStringProperty(container, vr::Prop_ModelNumber_String, kModelNumber);
            props->SetStringProperty(container, vr::Prop_RenderModelName_String, kRenderModel);

            bool emulate_vives = false;
            if (auto* settings = vr::VRSettings(); settings != nullptr) {
                vr::EVRSettingsError err = vr::VRSettingsError_None;
                const bool val = settings->GetBool(kSettingsSection, "emulateVives", &err);
                if (err == vr::VRSettingsError_None) {
                    emulate_vives = val;
                }
            }
            props->SetStringProperty(
                container,
                vr::Prop_InputProfilePath_String,
                emulate_vives ? kViveInputProfile : kInputProfile);
        }

        slimevr_driver_on_device_activated(runtime_, body_part_);
        return vr::VRInitError_None;
    }

    void Deactivate() override {
        object_id_.store(vr::k_unTrackedDeviceIndexInvalid, std::memory_order_release);
        slimevr_driver_on_device_deactivated(runtime_, body_part_);
    }

    void EnterStandby() override {}

    void* GetComponent(const char* /*pchComponentNameAndVersion*/) override {
        return nullptr;
    }

    void DebugRequest(
        const char* /*pchRequest*/,
        char* pchResponseBuffer,
        uint32_t unResponseBufferSize) override {
        if (pchResponseBuffer != nullptr && unResponseBufferSize >= 1) {
            pchResponseBuffer[0] = '\0';
        }
    }

    vr::DriverPose_t GetPose() override {
        CDriverPose raw{};
        slimevr_driver_get_pose(runtime_, body_part_, &raw);
        return to_openvr_pose(raw);
    }

private:
    uint8_t body_part_;
    SlimeVrDriverRuntime* runtime_;
    std::atomic<vr::TrackedDeviceIndex_t> object_id_{vr::k_unTrackedDeviceIndexInvalid};
};

class OpenVrProvider final : public vr::IServerTrackedDeviceProvider {
public:
    vr::EVRInitError Init(vr::IVRDriverContext* pDriverContext) override {
        VR_INIT_SERVER_DRIVER_CONTEXT(pDriverContext);

        hmd_ready_ = false;
        CHostCallbacks callbacks{};
        callbacks.ctx = this;
        callbacks.log_fn = &OpenVrProvider::cb_log;
        callbacks.add_virtual_tracker = &OpenVrProvider::cb_add_virtual_tracker;
        callbacks.update_virtual_pose = &OpenVrProvider::cb_update_virtual_pose;
        callbacks.update_virtual_battery = &OpenVrProvider::cb_update_virtual_battery;
        callbacks.get_raw_poses = &OpenVrProvider::cb_get_raw_poses;
        callbacks.get_device_meta = &OpenVrProvider::cb_get_device_meta;
        callbacks.get_chaperone_sources = &OpenVrProvider::cb_get_chaperone_sources;

        runtime_ = slimevr_driver_init(&callbacks);
        if (runtime_ == nullptr) {
            VR_CLEANUP_SERVER_DRIVER_CONTEXT();
            return vr::VRInitError_Driver_Failed;
        }
        return vr::VRInitError_None;
    }

    void Cleanup() override {
        if (runtime_ != nullptr) {
            slimevr_driver_cleanup(runtime_);
            runtime_ = nullptr;
        }
        {
            std::lock_guard<std::mutex> lock(devices_mutex_);
            devices_.clear();
        }
        hmd_ready_ = false;
        VR_CLEANUP_SERVER_DRIVER_CONTEXT();
    }

    const char* const* GetInterfaceVersions() override {
        return vr::k_InterfaceVersions;
    }

    void RunFrame() override {
        auto* host = vr::VRServerDriverHost();
        auto* props = vr::VRProperties();
        if (host != nullptr) {
            vr::VREvent_t event{};
            while (host->PollNextEvent(&event, sizeof(event))) {
                if (!hmd_ready_ && props != nullptr) {
                    const auto hmd_container =
                        props->TrackedDeviceToPropertyContainer(vr::k_unTrackedDeviceIndex_Hmd);
                    const int32_t hmd_class =
                        props->GetInt32Property(hmd_container, vr::Prop_DeviceClass_Int32);
                    if (hmd_class != vr::TrackedDeviceClass_Invalid) {
                        hmd_ready_ = true;
                    }
                }
            }
        }
        if (!hmd_ready_ && props != nullptr) {
            const auto hmd_container =
                props->TrackedDeviceToPropertyContainer(vr::k_unTrackedDeviceIndex_Hmd);
            if (hmd_container != vr::k_ulInvalidPropertyContainer) {
                const int32_t hmd_class =
                    props->GetInt32Property(hmd_container, vr::Prop_DeviceClass_Int32);
                if (hmd_class != vr::TrackedDeviceClass_Invalid) {
                    hmd_ready_ = true;
                }
            }
        }
        if (runtime_ != nullptr) {
            slimevr_driver_run_frame(runtime_, hmd_ready_ ? 1 : 0);
        }
    }

    bool ShouldBlockStandbyMode() override {
        return false;
    }

    void EnterStandby() override {}
    void LeaveStandby() override {}

private:
    static void cb_log(void* /*ctx*/, uint8_t /*level*/, const char* msg) {
        if (msg == nullptr) {
            return;
        }
        if (auto* log = vr::VRDriverLog(); log != nullptr) {
            std::string line = "[slimevr_rust] ";
            line.append(msg);
            line.push_back('\n');
            log->Log(line.c_str());
        }
    }

    static uint8_t cb_add_virtual_tracker(
        void* ctx,
        uint8_t body_part,
        const char* serial,
        const char* tracker_role) {
        auto* self = static_cast<OpenVrProvider*>(ctx);
        if (self == nullptr || serial == nullptr || self->runtime_ == nullptr) {
            return 0;
        }
        auto* host = vr::VRServerDriverHost();
        if (host == nullptr) {
            return 0;
        }

        VirtualTrackerDevice* raw_ptr = nullptr;
        {
            std::lock_guard<std::mutex> lock(self->devices_mutex_);
            if (self->devices_.find(body_part) != self->devices_.end()) {
                return 1;
            }
            auto dev = std::make_unique<VirtualTrackerDevice>(body_part, self->runtime_);
            raw_ptr = dev.get();
            self->devices_.emplace(body_part, std::move(dev));
        }

        if (tracker_role != nullptr && tracker_role[0] != '\0') {
            if (auto* settings = vr::VRSettings(); settings != nullptr) {
                std::string key = std::string("/devices/") + kDriverId + "/" + serial;
                settings->SetString(vr::k_pch_Trackers_Section, key.c_str(), tracker_role);
            }
        }

        const bool added =
            host->TrackedDeviceAdded(serial, vr::TrackedDeviceClass_GenericTracker, raw_ptr);
        if (!added) {
            std::lock_guard<std::mutex> lock(self->devices_mutex_);
            self->devices_.erase(body_part);
            return 0;
        }
        return 1;
    }

    static void cb_update_virtual_pose(void* ctx, uint8_t body_part, const CDriverPose* pose) {
        auto* self = static_cast<OpenVrProvider*>(ctx);
        if (self == nullptr || pose == nullptr) {
            return;
        }
        vr::TrackedDeviceIndex_t object_id = vr::k_unTrackedDeviceIndexInvalid;
        {
            std::lock_guard<std::mutex> lock(self->devices_mutex_);
            auto it = self->devices_.find(body_part);
            if (it != self->devices_.end()) {
                object_id = it->second->object_id();
            }
        }
        if (object_id == vr::k_unTrackedDeviceIndexInvalid) {
            return;
        }
        if (auto* host = vr::VRServerDriverHost(); host != nullptr) {
            const vr::DriverPose_t vr_pose = to_openvr_pose(*pose);
            host->TrackedDevicePoseUpdated(object_id, vr_pose, sizeof(vr::DriverPose_t));
        }
    }

    static void cb_update_virtual_battery(
        void* ctx,
        uint8_t body_part,
        float battery_pct,
        uint8_t charging) {
        auto* self = static_cast<OpenVrProvider*>(ctx);
        if (self == nullptr) {
            return;
        }
        vr::TrackedDeviceIndex_t object_id = vr::k_unTrackedDeviceIndexInvalid;
        {
            std::lock_guard<std::mutex> lock(self->devices_mutex_);
            auto it = self->devices_.find(body_part);
            if (it != self->devices_.end()) {
                object_id = it->second->object_id();
            }
        }
        if (object_id == vr::k_unTrackedDeviceIndexInvalid) {
            return;
        }
        auto* props = vr::VRProperties();
        if (props == nullptr) {
            return;
        }
        const auto container = props->TrackedDeviceToPropertyContainer(object_id);
        if (!props->GetBoolProperty(container, vr::Prop_DeviceProvidesBatteryStatus_Bool)) {
            props->SetBoolProperty(container, vr::Prop_DeviceProvidesBatteryStatus_Bool, true);
        }
        props->SetBoolProperty(container, vr::Prop_DeviceIsCharging_Bool, charging != 0);
        props->SetFloatProperty(container, vr::Prop_DeviceBatteryPercentage_Float, battery_pct);
    }

    static uint32_t cb_get_raw_poses(
        void* /*ctx*/,
        CFeederPoseSample* out_poses,
        uint32_t max_count,
        uint64_t* out_universe_id,
        uint8_t* out_has_universe) {
        if (out_has_universe != nullptr) {
            *out_has_universe = 0;
        }
        if (out_poses == nullptr || max_count == 0) {
            return 0;
        }
        auto* host = vr::VRServerDriverHost();
        auto* props = vr::VRProperties();
        if (host == nullptr || props == nullptr) {
            return 0;
        }

        std::array<vr::TrackedDevicePose_t, vr::k_unMaxTrackedDeviceCount> poses{};
        host->GetRawTrackedDevicePoses(0.0f, poses.data(), static_cast<uint32_t>(poses.size()));

        const auto hmd_container =
            props->TrackedDeviceToPropertyContainer(vr::k_unTrackedDeviceIndex_Hmd);
        if (hmd_container != vr::k_ulInvalidPropertyContainer) {
            vr::ETrackedPropertyError err = vr::TrackedProp_Success;
            const uint64_t uni =
                props->GetUint64Property(hmd_container, vr::Prop_CurrentUniverseId_Uint64, &err);
            if (err == vr::TrackedProp_Success && out_universe_id != nullptr &&
                out_has_universe != nullptr) {
                *out_universe_id = uni;
                *out_has_universe = 1;
            }
        }

        uint32_t written = 0;
        const uint32_t limit =
            max_count < vr::k_unMaxTrackedDeviceCount ? max_count : vr::k_unMaxTrackedDeviceCount;
        for (uint32_t index = 0; index < limit; ++index) {
            const auto container = props->TrackedDeviceToPropertyContainer(index);
            if (container == vr::k_ulInvalidPropertyContainer) {
                continue;
            }
            const vr::TrackedDevicePose_t& p = poses[index];
            CFeederPoseSample sample{};
            sample.device_index = index;
            sample.device_class = props->GetInt32Property(container, vr::Prop_DeviceClass_Int32);
            sample.tracking_result = static_cast<int32_t>(p.eTrackingResult);
            sample.device_is_connected = p.bDeviceIsConnected ? 1 : 0;
            sample.pose_is_valid = p.bPoseIsValid ? 1 : 0;
            if (p.bDeviceIsConnected &&
                props->GetBoolProperty(container, vr::Prop_DeviceProvidesBatteryStatus_Bool)) {
                sample.has_battery = 1;
                sample.is_charging =
                    props->GetBoolProperty(container, vr::Prop_DeviceIsCharging_Bool) ? 1 : 0;
                sample.battery_percentage =
                    props->GetFloatProperty(container, vr::Prop_DeviceBatteryPercentage_Float);
            }
            for (int r = 0; r < 3; ++r) {
                for (int c = 0; c < 4; ++c) {
                    sample.matrix_3x4[r * 4 + c] = p.mDeviceToAbsoluteTracking.m[r][c];
                }
            }
            sample.velocity[0] = p.vVelocity.v[0];
            sample.velocity[1] = p.vVelocity.v[1];
            sample.velocity[2] = p.vVelocity.v[2];
            sample.angular_velocity[0] = p.vAngularVelocity.v[0];
            sample.angular_velocity[1] = p.vAngularVelocity.v[1];
            sample.angular_velocity[2] = p.vAngularVelocity.v[2];

            out_poses[written++] = sample;
        }
        return written;
    }

    static uint8_t cb_get_device_meta(
        void* /*ctx*/,
        uint32_t device_index,
        void (*cb)(void* user_data, const CFeederDeviceMeta* meta),
        void* user_data) {
        if (cb == nullptr) {
            return 0;
        }
        auto* props = vr::VRProperties();
        if (props == nullptr) {
            return 0;
        }
        const auto container = props->TrackedDeviceToPropertyContainer(device_index);
        if (container == vr::k_ulInvalidPropertyContainer) {
            return 0;
        }

        vr::ETrackedPropertyError err = vr::TrackedProp_Success;
        const std::string tracking_system =
            props->GetStringProperty(container, vr::Prop_TrackingSystemName_String, &err);
        if (err != vr::TrackedProp_Success) {
            return 0;
        }
        const int32_t device_class =
            props->GetInt32Property(container, vr::Prop_DeviceClass_Int32, &err);
        if (err != vr::TrackedProp_Success) {
            return 0;
        }
        const int32_t role_hint =
            props->GetInt32Property(container, vr::Prop_ControllerRoleHint_Int32, &err);
        const int32_t controller_role_hint = (err == vr::TrackedProp_Success) ? role_hint : 0;

        const std::string serial =
            props->GetStringProperty(container, vr::Prop_SerialNumber_String, &err);
        const std::string model =
            props->GetStringProperty(container, vr::Prop_ModelNumber_String, &err);
        const std::string manufacturer =
            props->GetStringProperty(container, vr::Prop_ManufacturerName_String, &err);
        const std::string controller_type =
            props->GetStringProperty(container, vr::Prop_ControllerType_String, &err);

        CFeederDeviceMeta meta{};
        meta.device_index = device_index;
        meta.device_class = device_class;
        meta.controller_role_hint = controller_role_hint;
        meta.tracking_system = tracking_system.c_str();
        meta.serial = serial.c_str();
        meta.model = model.c_str();
        meta.manufacturer = manufacturer.c_str();
        meta.controller_type = controller_type.c_str();

        cb(user_data, &meta);
        return 1;
    }

    static void cb_get_chaperone_sources(
        void* /*ctx*/,
        void (*cb)(void* user_data, const char* driver_json, const char* driver_path),
        void* user_data) {
        if (cb == nullptr) {
            return;
        }
        auto* props = vr::VRProperties();
        if (props == nullptr) {
            cb(user_data, "", "");
            return;
        }
        const auto hmd_container =
            props->TrackedDeviceToPropertyContainer(vr::k_unTrackedDeviceIndex_Hmd);
        if (hmd_container == vr::k_ulInvalidPropertyContainer) {
            cb(user_data, "", "");
            return;
        }
        const std::string json =
            props->GetStringProperty(hmd_container, vr::Prop_DriverProvidedChaperoneJson_String);
        const std::string path =
            props->GetStringProperty(hmd_container, vr::Prop_DriverProvidedChaperonePath_String);
        cb(user_data, json.c_str(), path.c_str());
    }

    SlimeVrDriverRuntime* runtime_ = nullptr;
    bool hmd_ready_ = false;
    std::mutex devices_mutex_;
    std::unordered_map<uint8_t, std::unique_ptr<VirtualTrackerDevice>> devices_;
};

OpenVrProvider& global_provider() {
    static OpenVrProvider instance;
    return instance;
}

}  // namespace

extern "C" void* adapter_hmd_driver_factory(const char* interface_name, int* return_code) {
    if (interface_name != nullptr &&
        std::strcmp(interface_name, vr::IServerTrackedDeviceProvider_Version) == 0) {
        if (return_code != nullptr) {
            *return_code = vr::VRInitError_None;
        }
        return &global_provider();
    }
    if (return_code != nullptr) {
        *return_code = vr::VRInitError_Init_InterfaceNotFound;
    }
    return nullptr;
}
