#include "driver_ffi.h"

#include <openvr_driver.h>

#include <algorithm>
#include <array>
#include <atomic>
#include <cctype>
#include <chrono>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <memory>
#include <mutex>
#include <shared_mutex>
#include <string>
#include <thread>
#include <time.h>
#include <unordered_map>
#include <vector>

#if defined(_WIN64)
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
#elif defined(__linux__) && defined(__x86_64__)
#include <charconv>
#include <cstdio>
#include <sys/mman.h>
#include <unistd.h>
#endif

namespace {

constexpr const char* kDriverId = "dangofbt";
constexpr const char* kSettingsSection = "driver_dangofbt";
constexpr const char* kNativeHandSides = "nativeHandSides";
constexpr const char* kManufacturer = "DangoVR";
constexpr const char* kModelNumber = "DangoFBT Virtual Tracker";
struct TrackerModels {
    uint64_t wifi = 0;
    uint64_t hid = 0;

    const char* for_part(uint8_t part) const {
        const uint64_t bit = 1ULL << part;
        if (wifi & bit) return "{dangofbt}/rendermodels/wifi_tracker";
        if (hid & bit) return "{dangofbt}/rendermodels/hid_tracker";
        return "{dangofbt}/rendermodels/virtual_tracker";
    }
};
constexpr const char* kInputProfile = "{dangofbt}/input/dangofbt_tracker_profile.json";
constexpr const char* kHandProfile = "{dangofbt}/input/dangofbt_hand_profile.json";
constexpr const char* kViveInputProfile = "{htc}/input/vive_tracker_profile.json";

constexpr uint8_t kHookDisabled = 0;
constexpr uint8_t kHookRuntimeUnsupported = 3;
constexpr uint8_t kHookInstallFailed = 4;
constexpr uint8_t kHookActive = 5;

// TrackedDevicePoseUpdated is slot 1 in IVRServerDriverHost_006 (slot 0 = TrackedDeviceAdded).
constexpr size_t kPoseUpdatedVtableSlot = 1;

using PoseUpdatedFn = void (*)(
    vr::IVRServerDriverHost* self,
    uint32_t unWhichDevice,
    const vr::DriverPose_t& newPose,
    uint32_t unPoseStructSize);

std::atomic<PoseUpdatedFn> g_orig_pose_updated{nullptr};
std::atomic<void**> g_hooked_vtable_slot{nullptr};
std::atomic<bool> g_hook_installed{false};
std::atomic<bool> g_hook_accepting{false};
std::atomic<uint64_t> g_managed_mask{0};
std::atomic<uint64_t> g_suppress_native_mask{0};
std::atomic<uint64_t> g_intercept_loss_mask{0};
std::atomic<uint64_t> g_own_virtual_mask{0};
std::atomic<uint64_t> g_native_seen_mask{0};
std::atomic<uint64_t> g_native_connected_mask{0};
std::array<std::atomic<vr::IVRServerDriverHost*>, vr::k_unMaxTrackedDeviceCount> g_device_host{};
std::array<std::atomic<int32_t>, vr::k_unMaxTrackedDeviceCount> g_native_forward_inflight{};
std::shared_mutex g_mailbox_lifetime;
DangoFbtDriverRuntime* g_runtime_ptr = nullptr;

constexpr uint64_t kRunFrameDrainTimeoutNs = 5ULL * 1000ULL * 1000ULL;
constexpr uint64_t kCleanupDrainTimeoutNs = 50ULL * 1000ULL * 1000ULL;

uint64_t monotonic_now_ns() {
#if defined(_WIN32)
    LARGE_INTEGER counter{}, frequency{};
    if (QueryPerformanceCounter(&counter) && QueryPerformanceFrequency(&frequency) &&
        counter.QuadPart >= 0 && frequency.QuadPart > 0) {
        const uint64_t ticks = static_cast<uint64_t>(counter.QuadPart);
        const uint64_t hz = static_cast<uint64_t>(frequency.QuadPart);
        return (ticks / hz) * 1000000000ULL + (ticks % hz) * 1000000000ULL / hz;
    }
#else
    timespec now{};
    if (clock_gettime(CLOCK_MONOTONIC, &now) == 0) {
        return static_cast<uint64_t>(now.tv_sec) * 1000000000ULL +
               static_cast<uint64_t>(now.tv_nsec);
    }
#endif
    return 0;
}

bool drain_atomic_counter(const std::atomic<int32_t>& counter, uint64_t timeout_ns) {
    if (counter.load(std::memory_order_acquire) <= 0) {
        return true;
    }
    const uint64_t start_ns = monotonic_now_ns();
    for (uint32_t spins = 0;; ++spins) {
        if (counter.load(std::memory_order_acquire) <= 0) {
            return true;
        }
        if (start_ns != 0) {
            if (monotonic_now_ns() - start_ns >= timeout_ns) {
                return false;
            }
        } else if (spins >= 1000) {
            return false;
        }
        if (spins < 64) {
            std::this_thread::yield();
        } else {
            std::this_thread::sleep_for(std::chrono::microseconds(100));
        }
    }
}

vr::DriverPose_t to_openvr_full_pose(const CFullDriverPose& src) {
    vr::DriverPose_t dst{};
    dst.poseTimeOffset = src.pose_time_offset;
    dst.qWorldFromDriverRotation.w = src.world_from_driver_rot_wxyz[0];
    dst.qWorldFromDriverRotation.x = src.world_from_driver_rot_wxyz[1];
    dst.qWorldFromDriverRotation.y = src.world_from_driver_rot_wxyz[2];
    dst.qWorldFromDriverRotation.z = src.world_from_driver_rot_wxyz[3];
    dst.vecWorldFromDriverTranslation[0] = src.world_from_driver_pos[0];
    dst.vecWorldFromDriverTranslation[1] = src.world_from_driver_pos[1];
    dst.vecWorldFromDriverTranslation[2] = src.world_from_driver_pos[2];
    dst.qDriverFromHeadRotation.w = src.driver_from_head_rot_wxyz[0];
    dst.qDriverFromHeadRotation.x = src.driver_from_head_rot_wxyz[1];
    dst.qDriverFromHeadRotation.y = src.driver_from_head_rot_wxyz[2];
    dst.qDriverFromHeadRotation.z = src.driver_from_head_rot_wxyz[3];
    dst.vecDriverFromHeadTranslation[0] = src.driver_from_head_pos[0];
    dst.vecDriverFromHeadTranslation[1] = src.driver_from_head_pos[1];
    dst.vecDriverFromHeadTranslation[2] = src.driver_from_head_pos[2];
    dst.vecPosition[0] = src.pos[0];
    dst.vecPosition[1] = src.pos[1];
    dst.vecPosition[2] = src.pos[2];
    dst.vecVelocity[0] = src.vel[0];
    dst.vecVelocity[1] = src.vel[1];
    dst.vecVelocity[2] = src.vel[2];
    dst.vecAcceleration[0] = src.acc[0];
    dst.vecAcceleration[1] = src.acc[1];
    dst.vecAcceleration[2] = src.acc[2];
    dst.qRotation.w = src.rot_wxyz[0];
    dst.qRotation.x = src.rot_wxyz[1];
    dst.qRotation.y = src.rot_wxyz[2];
    dst.qRotation.z = src.rot_wxyz[3];
    dst.vecAngularVelocity[0] = src.ang_vel[0];
    dst.vecAngularVelocity[1] = src.ang_vel[1];
    dst.vecAngularVelocity[2] = src.ang_vel[2];
    dst.vecAngularAcceleration[0] = src.ang_acc[0];
    dst.vecAngularAcceleration[1] = src.ang_acc[1];
    dst.vecAngularAcceleration[2] = src.ang_acc[2];
    dst.result = static_cast<vr::ETrackingResult>(src.tracking_result);
    dst.poseIsValid = src.pose_is_valid != 0;
    dst.willDriftInYaw = src.will_drift_in_yaw != 0;
    dst.shouldApplyHeadModel = src.should_apply_head_model != 0;
    dst.deviceIsConnected = src.device_is_connected != 0;
    return dst;
}

CFullDriverPose from_openvr_pose(const vr::DriverPose_t& src) {
    CFullDriverPose dst{};
    dst.pose_time_offset = src.poseTimeOffset;
    dst.world_from_driver_rot_wxyz[0] = src.qWorldFromDriverRotation.w;
    dst.world_from_driver_rot_wxyz[1] = src.qWorldFromDriverRotation.x;
    dst.world_from_driver_rot_wxyz[2] = src.qWorldFromDriverRotation.y;
    dst.world_from_driver_rot_wxyz[3] = src.qWorldFromDriverRotation.z;
    dst.world_from_driver_pos[0] = src.vecWorldFromDriverTranslation[0];
    dst.world_from_driver_pos[1] = src.vecWorldFromDriverTranslation[1];
    dst.world_from_driver_pos[2] = src.vecWorldFromDriverTranslation[2];
    dst.driver_from_head_rot_wxyz[0] = src.qDriverFromHeadRotation.w;
    dst.driver_from_head_rot_wxyz[1] = src.qDriverFromHeadRotation.x;
    dst.driver_from_head_rot_wxyz[2] = src.qDriverFromHeadRotation.y;
    dst.driver_from_head_rot_wxyz[3] = src.qDriverFromHeadRotation.z;
    dst.driver_from_head_pos[0] = src.vecDriverFromHeadTranslation[0];
    dst.driver_from_head_pos[1] = src.vecDriverFromHeadTranslation[1];
    dst.driver_from_head_pos[2] = src.vecDriverFromHeadTranslation[2];
    dst.pos[0] = src.vecPosition[0];
    dst.pos[1] = src.vecPosition[1];
    dst.pos[2] = src.vecPosition[2];
    dst.vel[0] = src.vecVelocity[0];
    dst.vel[1] = src.vecVelocity[1];
    dst.vel[2] = src.vecVelocity[2];
    dst.acc[0] = src.vecAcceleration[0];
    dst.acc[1] = src.vecAcceleration[1];
    dst.acc[2] = src.vecAcceleration[2];
    dst.rot_wxyz[0] = src.qRotation.w;
    dst.rot_wxyz[1] = src.qRotation.x;
    dst.rot_wxyz[2] = src.qRotation.y;
    dst.rot_wxyz[3] = src.qRotation.z;
    dst.ang_vel[0] = src.vecAngularVelocity[0];
    dst.ang_vel[1] = src.vecAngularVelocity[1];
    dst.ang_vel[2] = src.vecAngularVelocity[2];
    dst.ang_acc[0] = src.vecAngularAcceleration[0];
    dst.ang_acc[1] = src.vecAngularAcceleration[1];
    dst.ang_acc[2] = src.vecAngularAcceleration[2];
    dst.tracking_result = static_cast<int32_t>(src.result);
    dst.pose_is_valid = src.poseIsValid ? 1 : 0;
    dst.will_drift_in_yaw = src.willDriftInYaw ? 1 : 0;
    dst.should_apply_head_model = src.shouldApplyHeadModel ? 1 : 0;
    dst.device_is_connected = src.deviceIsConnected ? 1 : 0;
    dst.is_deactivation_synthetic = 0;
    return dst;
}

#if defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))

void hooked_pose_updated(
    vr::IVRServerDriverHost* self,
    uint32_t unWhichDevice,
    const vr::DriverPose_t& newPose,
    uint32_t unPoseStructSize) {
    const PoseUpdatedFn orig = g_orig_pose_updated.load(std::memory_order_acquire);

    // Zero-lock fast path for unmanaged devices, own virtual trackers, or disarmed hook.
    if (unWhichDevice >= 64 || unPoseStructSize < sizeof(vr::DriverPose_t) ||
        !g_hook_accepting.load(std::memory_order_acquire)) {
        if (orig != nullptr) {
            orig(self, unWhichDevice, newPose, unPoseStructSize);
        }
        return;
    }
    const uint64_t bit = 1ULL << unWhichDevice;
    if ((g_managed_mask.load(std::memory_order_acquire) & bit) == 0 ||
        (g_own_virtual_mask.load(std::memory_order_acquire) & bit) != 0) {
        if (orig != nullptr) {
            orig(self, unWhichDevice, newPose, unPoseStructSize);
        }
        return;
    }

    std::shared_lock mailbox(g_mailbox_lifetime);
    if (!g_runtime_ptr || !g_hook_accepting.load(std::memory_order_acquire)) {
        mailbox.unlock();
        if (orig != nullptr) {
            orig(self, unWhichDevice, newPose, unPoseStructSize);
        }
        return;
    }

    // Capture the physical driver's own IVRServerDriverHost* receiver and native connectivity.
    g_device_host[unWhichDevice].store(self, std::memory_order_release);
    g_native_seen_mask.fetch_or(bit, std::memory_order_acq_rel);
    if (newPose.deviceIsConnected) {
        g_native_connected_mask.fetch_or(bit, std::memory_order_acq_rel);
    } else {
        g_native_connected_mask.fetch_and(~bit, std::memory_order_acq_rel);
    }

    // Copy pre-hook native pose into bounded Rust mailbox.
    const CFullDriverPose c_pose = from_openvr_pose(newPose);
    dangofbt_driver_hook_native_pose(g_runtime_ptr, unWhichDevice, &c_pose);
    mailbox.unlock();

    // Zero-latency native passthrough when not suppressing override/recovering and not
    // intercepting an armed tracking/disconnect loss transition.
    const bool suppress_active =
        (g_suppress_native_mask.load(std::memory_order_acquire) & bit) != 0;
    const bool is_loss_frame = !newPose.deviceIsConnected || !newPose.poseIsValid ||
                               newPose.result != vr::TrackingResult_Running_OK;
    const bool intercept_loss =
        is_loss_frame && ((g_intercept_loss_mask.load(std::memory_order_acquire) & bit) != 0);
    if (suppress_active || intercept_loss) {
        return;
    }

    g_native_forward_inflight[unWhichDevice].fetch_add(1, std::memory_order_acq_rel);
    // Re-check suppression after publishing in-flight counter so RunFrame's entry drain
    // strictly orders the last native forward before the first synthetic submission.
    if ((g_suppress_native_mask.load(std::memory_order_acquire) & bit) == 0 && orig != nullptr) {
        orig(self, unWhichDevice, newPose, unPoseStructSize);
    }
    g_native_forward_inflight[unWhichDevice].fetch_sub(1, std::memory_order_acq_rel);
}

#if defined(__linux__) && defined(__x86_64__)
bool query_linux_page_prot(uintptr_t addr, int* out_prot) {
    FILE* fp = std::fopen("/proc/self/maps", "r");
    if (fp == nullptr) {
        return false;
    }
    char line[512];
    bool found = false;
    while (std::fgets(line, sizeof(line), fp) != nullptr) {
        // glibc 2.38 redirects sscanf to a symbol absent from older Steam runtimes.
        const char* limit = line + std::strlen(line);
        uintptr_t start = 0, end = 0;
        auto first = std::from_chars(line, limit, start, 16);
        if (first.ec != std::errc{} || first.ptr == limit || *first.ptr != '-') continue;
        auto last = std::from_chars(first.ptr + 1, limit, end, 16);
        if (last.ec != std::errc{} || limit - last.ptr < 5 || *last.ptr != ' ') continue;
        if (addr >= start && addr < end) {
            const char* perms = last.ptr + 1;
            int prot = 0;
            if (perms[0] == 'r') prot |= PROT_READ;
            if (perms[1] == 'w') prot |= PROT_WRITE;
            if (perms[2] == 'x') prot |= PROT_EXEC;
            *out_prot = prot;
            found = true;
            break;
        }
    }
    std::fclose(fp);
    return found;
}
#endif

#endif

void log_fn(void* /*ctx*/, uint8_t /*level*/, const char* msg) {
    if (msg == nullptr) {
        return;
    }
    if (auto* log = vr::VRDriverLog(); log != nullptr) {
        std::string line = "[dangofbt] ";
        line.append(msg);
        line.push_back('\n');
        log->Log(line.c_str());
    }
}

#if defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))
bool replace_callback(void** slot, void* expected, void* replacement) {
#if defined(_WIN64)
    DWORD old_protect = 0;
    if (!VirtualProtect(slot, sizeof(void*), PAGE_READWRITE, &old_protect)) return false;
    const bool changed = InterlockedCompareExchangePointer(slot, replacement, expected) == expected;
    DWORD unused_protect = 0;
    if (!VirtualProtect(slot, sizeof(void*), old_protect, &unused_protect)) {
        log_fn(nullptr, 3, "VirtualProtect failed to restore OpenVR callback page permissions");
    }
#else
    const long page_size = sysconf(_SC_PAGESIZE);
    if (page_size <= 0) return false;
    const auto addr = reinterpret_cast<uintptr_t>(slot);
    auto* page = reinterpret_cast<void*>(addr & ~(static_cast<uintptr_t>(page_size) - 1));
    int prot = 0;
    if (!query_linux_page_prot(addr, &prot) ||
        mprotect(page, page_size, PROT_READ | PROT_WRITE) != 0) return false;
    const bool changed = __atomic_compare_exchange_n(
        slot, &expected, replacement, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE);
    if (mprotect(page, page_size, prot) != 0) {
        log_fn(nullptr, 3, "mprotect failed to restore OpenVR callback page permissions");
    }
#endif
    return changed;
}

// Init, RunFrame and Cleanup are the only slot writers. Foreign callbacks only read originals.
bool ensure_pose_hook_installed(vr::IVRServerDriverHost* host) {
    if (g_hook_installed.load(std::memory_order_acquire)) return true;
    if (!host) return false;
    void** vtable = *reinterpret_cast<void***>(host);
    if (!vtable) return false;
    void** slot = &vtable[kPoseUpdatedVtableSlot];
    void* current = *slot;
    if (!current) return false;
    auto* hook = reinterpret_cast<void*>(&hooked_pose_updated);
    if (current != hook) {
        g_orig_pose_updated.store(reinterpret_cast<PoseUpdatedFn>(current), std::memory_order_release);
        if (!replace_callback(slot, current, hook)) {
            g_orig_pose_updated.store(nullptr, std::memory_order_release);
            return false;
        }
    }
    g_hooked_vtable_slot.store(slot, std::memory_order_release);
    g_hook_installed.store(true, std::memory_order_release);
    return true;
}

void try_restore_pose_hook() {
    void** slot = g_hooked_vtable_slot.load(std::memory_order_acquire);
    PoseUpdatedFn orig = g_orig_pose_updated.load(std::memory_order_acquire);
    auto* hook = reinterpret_cast<void*>(&hooked_pose_updated);
    if (slot && orig && *slot == hook && replace_callback(slot, hook, reinterpret_cast<void*>(orig))) {
        g_hook_installed.store(false, std::memory_order_release);
        g_hooked_vtable_slot.store(nullptr, std::memory_order_release);
    }
}

#endif  // defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))

bool is_blacklisted_controller_system(const std::string& system) {
    std::string lower;
    lower.reserve(system.size());
    for (unsigned char c : system) {
        lower.push_back(static_cast<char>(std::tolower(c)));
    }
    return lower == "dangofbt" || lower == "dangovr" || lower == "slimevr" ||
           lower == "slimevr_rust" || lower == "slimevr-rust" || lower == "slimevr_feeder" ||
           lower == "standable";
}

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

void publish_virtual_pose(vr::TrackedDeviceIndex_t id, const vr::DriverPose_t& pose) {
    if (auto* host = vr::VRServerDriverHost(); host != nullptr) {
        const PoseUpdatedFn orig = g_orig_pose_updated.load(std::memory_order_acquire);
        if (orig != nullptr) {
            orig(host, id, pose, sizeof(pose));
        } else {
            host->TrackedDevicePoseUpdated(id, pose, sizeof(pose));
        }
    }
}

class VirtualDevice : public vr::ITrackedDeviceServerDriver {
public:
    void EnterStandby() override {}
    void* GetComponent(const char*) override { return nullptr; }
    void DebugRequest(const char*, char* response, uint32_t size) override {
        if (response != nullptr && size > 0) response[0] = '\0';
    }
};

using HandBones = std::array<vr::VRBoneTransform_t, 31>;

void copy_hand_bones(HandBones& dst, const CBoneTransform* src) {
    static_assert(sizeof(CBoneTransform) == sizeof(vr::VRBoneTransform_t));
    static_assert(offsetof(CBoneTransform, orientation_wxyz) == offsetof(vr::VRBoneTransform_t, orientation));
    std::memcpy(dst.data(), src, dst.size() * sizeof(CBoneTransform));
}

template <typename Input>
bool submit_hand_bones(Input& input, vr::VRInputComponentHandle_t handle, const HandBones& bones) {
    for (auto range : {vr::VRSkeletalMotionRange_WithController,
                       vr::VRSkeletalMotionRange_WithoutController}) {
        if (input.UpdateSkeletonComponent(handle, range, bones.data(),
                static_cast<uint32_t>(bones.size())) != vr::VRInputError_None) {
            return false;
        }
    }
    return true;
}

using CreateSkeletonFn = vr::EVRInputError (*)(void*, vr::PropertyContainerHandle_t,
    const char*, const char*, const char*, vr::EVRSkeletalTrackingLevel,
    const vr::VRBoneTransform_t*, uint32_t, vr::VRInputComponentHandle_t*);
using UpdateSkeletonFn = vr::EVRInputError (*)(void*, vr::VRInputComponentHandle_t,
    vr::EVRSkeletalMotionRange, const vr::VRBoneTransform_t*, uint32_t);

// A legacy input interface may forward through the current one on the same thread.
thread_local bool bypass_skeleton = false;
struct SkeletonBypass {
    bool previous = bypass_skeleton;
    SkeletonBypass() { bypass_skeleton = true; }
    ~SkeletonBypass() { bypass_skeleton = previous; }
};

class NativeHands {
    struct Route {
        vr::PropertyContainerHandle_t container = vr::k_ulInvalidPropertyContainer;
        uint16_t coverage = 0;
        std::array<CBoneTransform, 31> measured{};
    };
    struct Frame {
        HandBones native{};
        bool valid = false;
        bool mixed = false;
    };
    struct Stream {
        void* input;
        UpdateSkeletonFn submit;
        vr::PropertyContainerHandle_t container;
        vr::VRInputComponentHandle_t handle;
        uint8_t side;
        Frame ranges[2]{};
    };
    struct PendingSend {
        void* input;
        UpdateSkeletonFn submit;
        vr::VRInputComponentHandle_t handle;
        vr::EVRSkeletalMotionRange range;
        HandBones bones;
        HandBones fallback;
        bool is_mixed;
    };

    static void queue_refresh(Stream& stream, const Route& route, std::vector<PendingSend>& out) {
        for (auto range : {vr::VRSkeletalMotionRange_WithController,
                           vr::VRSkeletalMotionRange_WithoutController}) {
            auto& frame = stream.ranges[range];
            if (!frame.valid || (!frame.mixed && route.container != stream.container)) {
                continue;
            }
            PendingSend send{
                stream.input, stream.submit, stream.handle, range, {}, frame.native, false};
            if (stream.container == route.container && route.coverage &&
                dangofbt_driver_mix_hand(route.coverage, route.measured.data(),
                    reinterpret_cast<const CBoneTransform*>(frame.native.data()),
                    reinterpret_cast<CBoneTransform*>(send.bones.data()))) {
                send.is_mixed = true;
                frame.mixed = true;
            } else {
                send.bones = frame.native;
                frame.mixed = false;
            }
            out.push_back(send);
        }
    }

    void flush_sends(const std::vector<PendingSend>& sends, uint64_t epoch = 0) {
        if (sends.empty()) return;
        SkeletonBypass bypass;
        for (const auto& send : sends) {
            // Submitting the first motion range can withdraw the route for both ranges.
            if (send.is_mixed && route_epoch_.load(std::memory_order_acquire) != epoch) {
                std::lock_guard<std::mutex> lock(mutex_);
                const auto current = std::find_if(streams_.begin(), streams_.end(),
                    [&](const Stream& stream) {
                        return stream.input == send.input && stream.handle == send.handle;
                    });
                if (current == streams_.end() || !current->ranges[send.range].mixed) continue;
            }
            const auto err = send.submit(send.input, send.handle, send.range, send.bones.data(), 31);
            if (err != vr::VRInputError_None && send.is_mixed) {
                const auto fb_err =
                    send.submit(send.input, send.handle, send.range, send.fallback.data(), 31);
                if (fb_err == vr::VRInputError_None) {
                    std::lock_guard<std::mutex> lock(mutex_);
                    for (auto& stream : streams_) {
                        if (stream.input == send.input && stream.handle == send.handle) {
                            stream.ranges[send.range].mixed = false;
                            break;
                        }
                    }
                }
            }
        }
    }

    void sync_atomics_locked() {
        uint8_t mask = 0;
        if (routes_[0].coverage != 0) mask |= 1;
        if (routes_[1].coverage != 0) mask |= 2;
        active_route_mask_.store(mask, std::memory_order_release);
        stream_count_.store(streams_.size(), std::memory_order_release);
    }

    // Leaf lock: never held while calling OpenVR UpdateSkeletonComponent or CreateSkeletonComponent.
    std::mutex mutex_;
    std::vector<Stream> streams_;
    Route routes_[2];
    bool accepting_ = false;
    std::atomic<uint8_t> active_route_mask_{0};
    std::atomic<size_t> stream_count_{0};
    std::atomic<uint64_t> route_epoch_{0};

public:
    void start() {
        std::lock_guard<std::mutex> lock(mutex_);
        accepting_ = true;
        sync_atomics_locked();
    }

    void stop() {
        std::vector<PendingSend> sends;
        {
            std::lock_guard<std::mutex> lock(mutex_);
            accepting_ = false;
            for (auto& route : routes_) {
                route.container = vr::k_ulInvalidPropertyContainer;
                route.coverage = 0;
            }
            route_epoch_.fetch_add(1, std::memory_order_acq_rel);
            for (auto& stream : streams_) queue_refresh(stream, routes_[stream.side], sends);
            streams_.clear();
            sync_atomics_locked();
        }
        flush_sends(sends);
    }

    vr::EVRInputError create(CreateSkeletonFn create_fn, UpdateSkeletonFn submit, void* input,
        vr::PropertyContainerHandle_t container, const char* name, const char* path, const char* base,
        vr::EVRSkeletalTrackingLevel level, const vr::VRBoneTransform_t* grip, uint32_t count,
        vr::VRInputComponentHandle_t* handle) {
        vr::EVRInputError error;
        {
            SkeletonBypass bypass;
            error = create_fn(input, container, name, path, base, level, grip, count, handle);
        }
        if (error != vr::VRInputError_None || !path || !handle ||
            *handle == vr::k_ulInvalidInputComponentHandle ||
            container == vr::k_ulInvalidPropertyContainer) return error;
        uint8_t side;
        if (std::strcmp(path, "/skeleton/hand/left") == 0) side = 0;
        else if (std::strcmp(path, "/skeleton/hand/right") == 0) side = 1;
        else return error;

        std::vector<PendingSend> sends;
        {
            std::lock_guard<std::mutex> lock(mutex_);
            if (!accepting_) return error;
            for (auto it = streams_.begin(); it != streams_.end();) {
                const bool same_handle = it->input == input && it->handle == *handle;
                const bool same_hand = it->container == container && it->side == side;
                if (same_handle && same_hand) return error;
                if (same_handle || same_hand) {
                    if (!same_handle) queue_refresh(*it, Route{}, sends);
                    it = streams_.erase(it);
                } else {
                    ++it;
                }
            }
            streams_.push_back(Stream{input, submit, container, *handle, side});
            sync_atomics_locked();
        }
        flush_sends(sends);
        return error;
    }

    vr::EVRInputError update(UpdateSkeletonFn submit, void* input, vr::VRInputComponentHandle_t handle,
        vr::EVRSkeletalMotionRange range, const vr::VRBoneTransform_t* bones, uint32_t count) {
        const bool trackable = bones && count == 31 &&
            (range == vr::VRSkeletalMotionRange_WithController ||
             range == vr::VRSkeletalMotionRange_WithoutController);
        if (!trackable || stream_count_.load(std::memory_order_acquire) == 0) {
            SkeletonBypass bypass;
            return submit(input, handle, range, bones, count);
        }

        // Fast path with no active glove route: pass straight through to OpenVR unlocked,
        // then cache the native pose under the leaf lock for future route activation.
        if (active_route_mask_.load(std::memory_order_acquire) == 0) {
            vr::EVRInputError error;
            {
                SkeletonBypass bypass;
                error = submit(input, handle, range, bones, count);
            }
            if (error != vr::VRInputError_None) {
                return error;
            }
            HandBones mixed{};
            bool replay_mixed = false;
            uint64_t epoch = 0;
            {
                std::lock_guard<std::mutex> lock(mutex_);
                for (auto& stream : streams_) {
                    if (stream.handle != handle || stream.input != input) continue;
                    auto& frame = stream.ranges[range];
                    std::memcpy(frame.native.data(), bones, sizeof(HandBones));
                    frame.valid = true;
                    const auto& route = routes_[stream.side];
                    if (stream.container == route.container && route.coverage &&
                        dangofbt_driver_mix_hand(route.coverage, route.measured.data(),
                            reinterpret_cast<const CBoneTransform*>(bones),
                            reinterpret_cast<CBoneTransform*>(mixed.data()))) {
                        frame.mixed = true;
                        replay_mixed = true;
                        epoch = route_epoch_.load(std::memory_order_acquire);
                    } else {
                        frame.mixed = false;
                    }
                    break;
                }
            }
            if (replay_mixed) {
                SkeletonBypass bypass;
                if (submit(input, handle, range, mixed.data(), 31) != vr::VRInputError_None) {
                    std::lock_guard<std::mutex> lock(mutex_);
                    for (auto& stream : streams_) {
                        if (stream.handle == handle && stream.input == input) {
                            stream.ranges[range].mixed = false;
                            break;
                        }
                    }
                } else if (route_epoch_.load(std::memory_order_acquire) != epoch) {
                    bool withdrawn = false;
                    {
                        std::lock_guard<std::mutex> lock(mutex_);
                        bool found = false;
                        for (auto& stream : streams_) {
                            if (stream.handle != handle || stream.input != input) continue;
                            found = true;
                            const auto& route = routes_[stream.side];
                            if (stream.container != route.container || !route.coverage) {
                                stream.ranges[range].mixed = false;
                                withdrawn = true;
                            }
                            break;
                        }
                        if (!found) withdrawn = true;
                    }
                    if (withdrawn) {
                        submit(input, handle, range, bones, 31);
                    }
                }
            }
            return error;
        }

        // Active route path: copy the route under the leaf lock and invoke OpenVR unlocked.
        Route route_snapshot{};
        bool has_stream = false;
        bool should_mix = false;
        uint64_t epoch = 0;
        {
            std::lock_guard<std::mutex> lock(mutex_);
            epoch = route_epoch_.load(std::memory_order_acquire);
            for (const auto& stream : streams_) {
                if (stream.handle != handle || stream.input != input) continue;
                has_stream = true;
                const auto& route = routes_[stream.side];
                if (stream.container == route.container && route.coverage) {
                    route_snapshot = route;
                    should_mix = true;
                }
                break;
            }
        }
        if (!has_stream) {
            SkeletonBypass bypass;
            return submit(input, handle, range, bones, count);
        }

        HandBones mixed{};
        bool sent_mixed = false;
        vr::EVRInputError error = vr::VRInputError_None;
        {
            SkeletonBypass bypass;
            if (should_mix &&
                dangofbt_driver_mix_hand(route_snapshot.coverage, route_snapshot.measured.data(),
                    reinterpret_cast<const CBoneTransform*>(bones),
                    reinterpret_cast<CBoneTransform*>(mixed.data()))) {
                error = submit(input, handle, range, mixed.data(), 31);
                if (error == vr::VRInputError_None) {
                    sent_mixed = true;
                } else {
                    error = submit(input, handle, range, bones, 31);
                }
            } else {
                error = submit(input, handle, range, bones, 31);
            }
        }

        bool withdrawn_after_mix = false;
        if (error == vr::VRInputError_None) {
            std::lock_guard<std::mutex> lock(mutex_);
            bool found = false;
            for (auto& stream : streams_) {
                if (stream.handle != handle || stream.input != input) continue;
                found = true;
                auto& frame = stream.ranges[range];
                std::memcpy(frame.native.data(), bones, sizeof(HandBones));
                frame.valid = true;
                if (sent_mixed) {
                    const auto& route = routes_[stream.side];
                    if (route_epoch_.load(std::memory_order_acquire) != epoch &&
                        (stream.container != route.container || !route.coverage)) {
                        frame.mixed = false;
                        withdrawn_after_mix = true;
                    } else {
                        frame.mixed = true;
                    }
                } else {
                    frame.mixed = false;
                }
                break;
            }
            if (sent_mixed && !found) {
                withdrawn_after_mix = true;
            }
        }
        if (withdrawn_after_mix) {
            SkeletonBypass bypass;
            submit(input, handle, range, bones, 31);
        }
        return error;
    }

    uint8_t missing(const std::array<vr::PropertyContainerHandle_t, 2>& targets) {
        uint8_t mask = (targets[0] ? 1 : 0) | (targets[1] ? 2 : 0);
        if (!mask) return 0;
        std::lock_guard<std::mutex> lock(mutex_);
        for (const auto& stream : streams_) {
            if (targets[stream.side] == stream.container) mask &= ~(1u << stream.side);
        }
        return mask;
    }

    void route(uint8_t side, vr::PropertyContainerHandle_t container,
               const CBoneTransform* bones, uint16_t coverage) {
        std::vector<PendingSend> sends;
        uint64_t epoch;
        {
            std::lock_guard<std::mutex> lock(mutex_);
            auto& route = routes_[side];
            const bool enabled = accepting_ && container != vr::k_ulInvalidPropertyContainer &&
                                 bones && (coverage & 0x7fff);
            if (!enabled && !route.coverage) return;
            route.container = enabled ? container : vr::k_ulInvalidPropertyContainer;
            route.coverage = enabled ? coverage : 0;
            if (enabled) std::memcpy(route.measured.data(), bones, sizeof(route.measured));
            epoch = route_epoch_.fetch_add(1, std::memory_order_acq_rel) + 1;
            sync_atomics_locked();
            for (auto& stream : streams_) {
                if (stream.side != side) continue;
                queue_refresh(stream, route, sends);
            }
        }
        flush_sends(sends, epoch);
    }

    void detach(vr::PropertyContainerHandle_t container) {
        std::lock_guard<std::mutex> lock(mutex_);
        bool route_changed = false;
        for (auto& route : routes_) {
            if (route.container == container) {
                route.container = vr::k_ulInvalidPropertyContainer;
                route.coverage = 0;
                route_changed = true;
            }
        }
        if (route_changed) {
            route_epoch_.fetch_add(1, std::memory_order_acq_rel);
        }
        streams_.erase(std::remove_if(streams_.begin(), streams_.end(),
            [container](const Stream& stream) { return stream.container == container; }),
            streams_.end());
        sync_atomics_locked();
    }
};

NativeHands native_hands;

template <int Version, NativeHands& hands = native_hands>
struct SkeletonCallbacks {
    static inline std::atomic<CreateSkeletonFn> original_create{};
    static inline std::atomic<UpdateSkeletonFn> original_update{};
    static inline std::atomic<bool> accepting{true};
    static inline std::atomic<int32_t> inflight{0};
    static inline std::atomic<void**> table{nullptr};

    static vr::EVRInputError create(void* input, vr::PropertyContainerHandle_t container,
        const char* name, const char* path, const char* base, vr::EVRSkeletalTrackingLevel level,
        const vr::VRBoneTransform_t* grip, uint32_t count, vr::VRInputComponentHandle_t* handle) {
        const auto fn = original_create.load(std::memory_order_acquire);
        if (bypass_skeleton || !accepting.load(std::memory_order_acquire)) {
            return fn(input, container, name, path, base, level, grip, count, handle);
        }
        inflight.fetch_add(1, std::memory_order_acq_rel);
        vr::EVRInputError error;
        if (!accepting.load(std::memory_order_acquire)) {
            error = fn(input, container, name, path, base, level, grip, count, handle);
        } else {
            error = hands.create(fn, original_update.load(std::memory_order_acquire),
                                 input, container, name, path, base, level, grip, count, handle);
        }
        inflight.fetch_sub(1, std::memory_order_acq_rel);
        return error;
    }

    static vr::EVRInputError update(void* input, vr::VRInputComponentHandle_t handle,
        vr::EVRSkeletalMotionRange range, const vr::VRBoneTransform_t* bones, uint32_t count) {
        const auto fn = original_update.load(std::memory_order_acquire);
        if (bypass_skeleton || !accepting.load(std::memory_order_acquire)) {
            return fn(input, handle, range, bones, count);
        }
        inflight.fetch_add(1, std::memory_order_acq_rel);
        vr::EVRInputError error;
        if (!accepting.load(std::memory_order_acquire)) {
            error = fn(input, handle, range, bones, count);
        } else {
            error = hands.update(fn, input, handle, range, bones, count);
        }
        inflight.fetch_sub(1, std::memory_order_acq_rel);
        return error;
    }

#if defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))
    // IVRDriverInput_003 and _004 share slots 5 and 6. _002 lacks the tracking-level argument.
    static void install(void* input) {
        if (!input) return;
        auto** slots = *reinterpret_cast<void***>(input);
        if (!slots || !slots[5] || !slots[6]) return;
        // A later hook may still forward to us. Never capture it as our own original.
        if (slots != table.load(std::memory_order_acquire)) {
            original_create.store(reinterpret_cast<CreateSkeletonFn>(slots[5]), std::memory_order_release);
            original_update.store(reinterpret_cast<UpdateSkeletonFn>(slots[6]), std::memory_order_release);
            table.store(slots, std::memory_order_release);
        }
        auto* prev_update = reinterpret_cast<void*>(original_update.load(std::memory_order_acquire));
        auto* prev_create = reinterpret_cast<void*>(original_create.load(std::memory_order_acquire));
        accepting.store(true, std::memory_order_release);
        if ((slots[6] == prev_update &&
             !replace_callback(slots + 6, prev_update, reinterpret_cast<void*>(&update))) ||
            (slots[5] == prev_create &&
             !replace_callback(slots + 5, prev_create, reinterpret_cast<void*>(&create)))) {
            uninstall(kRunFrameDrainTimeoutNs);
        }
    }

    static void uninstall(uint64_t timeout_ns) {
        accepting.store(false, std::memory_order_release);
        auto** slots = table.load(std::memory_order_acquire);
        if (!slots) return;
        auto* prev_create = reinterpret_cast<void*>(original_create.load(std::memory_order_acquire));
        auto* prev_update = reinterpret_cast<void*>(original_update.load(std::memory_order_acquire));
        if (slots[5] == reinterpret_cast<void*>(&create)) {
            replace_callback(slots + 5, reinterpret_cast<void*>(&create), prev_create);
        }
        if (slots[6] == reinterpret_cast<void*>(&update)) {
            replace_callback(slots + 6, reinterpret_cast<void*>(&update), prev_update);
        }
        if (slots[5] == prev_create && slots[6] == prev_update) {
            table.store(nullptr, std::memory_order_release);
        }
        if (!drain_atomic_counter(inflight, timeout_ns)) {
            log_fn(nullptr, 2, "Timed out draining in-flight skeleton hook callbacks");
        }
    }
#endif
};

template <typename Context>
void start_native_hands(Context* context) {
#if defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))
    native_hands.start();
    vr::EVRInitError error = vr::VRInitError_None;
    void* current = context->GetGenericInterface(vr::IVRDriverInput_Version, &error);
    if (error == vr::VRInitError_None) SkeletonCallbacks<4>::install(current);
    void* legacy = context->GetGenericInterface("IVRDriverInput_003", &error);
    if (legacy && error == vr::VRInitError_None &&
        (!current || *reinterpret_cast<void***>(legacy) != *reinterpret_cast<void***>(current))) {
        SkeletonCallbacks<3>::install(legacy);
    }
#endif
}

void stop_native_hands(uint64_t timeout_ns) {
#if defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))
    SkeletonCallbacks<3>::uninstall(timeout_ns);
    SkeletonCallbacks<4>::uninstall(timeout_ns);
#endif
    native_hands.stop();
}

class SkeletalHandDevice final : public VirtualDevice {
public:
    SkeletalHandDevice(bool left, bool full)
        : left_(left), level_(full ? vr::VRSkeletalTracking_Full : vr::VRSkeletalTracking_Partial) {}

    vr::EVRInitError Activate(uint32_t id) override {
        auto* props = vr::VRProperties();
        auto* input = vr::VRDriverInput();
        if (!props || !input) return vr::VRInitError_Driver_Failed;
        const auto container = props->TrackedDeviceToPropertyContainer(id);
        props->SetStringProperty(container, vr::Prop_TrackingSystemName_String, kDriverId);
        props->SetStringProperty(container, vr::Prop_ManufacturerName_String, kManufacturer);
        props->SetStringProperty(container, vr::Prop_ModelNumber_String, "DangoFBT Glove");
        props->SetStringProperty(container, vr::Prop_ControllerType_String, "dangofbt_hand");
        props->SetStringProperty(container, vr::Prop_InputProfilePath_String, kHandProfile);
        props->SetInt32Property(container, vr::Prop_ControllerRoleHint_Int32,
            left_ ? vr::TrackedControllerRole_LeftHand : vr::TrackedControllerRole_RightHand);
        props->SetInt32Property(container, vr::Prop_ControllerHandSelectionPriority_Int32, -1);

        vr::VRInputComponentHandle_t handle = vr::k_ulInvalidInputComponentHandle;
        {
            SkeletonBypass bypass;
            const auto error = input->CreateSkeletonComponent(
                container, left_ ? "/input/skeleton/left" : "/input/skeleton/right",
                left_ ? "/skeleton/hand/left" : "/skeleton/hand/right",
                "/pose/raw", level_, nullptr, 0, &handle);
            if (error != vr::VRInputError_None || handle == vr::k_ulInvalidInputComponentHandle) {
                log_fn(nullptr, 2, "CreateSkeletonComponent failed for DangoFBT glove");
                return vr::VRInitError_Driver_Failed;
            }
        }
        {
            std::lock_guard<std::mutex> lock(mutex_);
            id_ = id;
            handle_ = handle;
            pending_publish_ = true;
        }
        if (id < 64) g_own_virtual_mask.fetch_or(1ULL << id, std::memory_order_acq_rel);
        return vr::VRInitError_None;
    }

    void Deactivate() override {
        vr::TrackedDeviceIndex_t prev = vr::k_unTrackedDeviceIndexInvalid;
        {
            std::lock_guard<std::mutex> lock(mutex_);
            prev = id_;
            id_ = vr::k_unTrackedDeviceIndexInvalid;
            handle_ = vr::k_ulInvalidInputComponentHandle;
            pending_publish_ = false;
        }
        if (prev < 64) g_own_virtual_mask.fetch_and(~(1ULL << prev), std::memory_order_acq_rel);
    }

    vr::DriverPose_t GetPose() override {
        std::lock_guard<std::mutex> lock(mutex_);
        return pose_;
    }

    void update(const CDriverPose* pose, const CBoneTransform* bones) {
        vr::TrackedDeviceIndex_t id = vr::k_unTrackedDeviceIndexInvalid;
        vr::VRInputComponentHandle_t handle = vr::k_ulInvalidInputComponentHandle;
        vr::DriverPose_t pose_snapshot{};
        HandBones bones_snapshot{};
        {
            std::lock_guard<std::mutex> lock(mutex_);
            if (pose && bones) {
                pose_ = to_openvr_pose(*pose);
                copy_hand_bones(bones_, bones);
            } else {
                pose_.deviceIsConnected = false;
                pose_.poseIsValid = false;
                pose_.result = vr::TrackingResult_Uninitialized;
            }
            id = id_;
            handle = handle_;
            if (id != vr::k_unTrackedDeviceIndexInvalid) {
                pose_snapshot = pose_;
                bones_snapshot = bones_;
                pending_publish_ = false;
            }
        }
        if (id != vr::k_unTrackedDeviceIndexInvalid) {
            publish_snapshot(id, handle, pose_snapshot, bones_snapshot);
        }
    }

    void flush_if_activated() {
        vr::TrackedDeviceIndex_t id = vr::k_unTrackedDeviceIndexInvalid;
        vr::VRInputComponentHandle_t handle = vr::k_ulInvalidInputComponentHandle;
        vr::DriverPose_t pose_snapshot{};
        HandBones bones_snapshot{};
        {
            std::lock_guard<std::mutex> lock(mutex_);
            if (!pending_publish_ || id_ == vr::k_unTrackedDeviceIndexInvalid) {
                return;
            }
            pending_publish_ = false;
            id = id_;
            handle = handle_;
            pose_snapshot = pose_;
            bones_snapshot = bones_;
        }
        publish_snapshot(id, handle, pose_snapshot, bones_snapshot);
    }

private:
    void publish_snapshot(vr::TrackedDeviceIndex_t id, vr::VRInputComponentHandle_t handle,
                          vr::DriverPose_t pose, const HandBones& bones) {
        if (pose.deviceIsConnected) {
            auto* input = vr::VRDriverInput();
            bool ok = false;
            if (input) {
                SkeletonBypass bypass;
                ok = submit_hand_bones(*input, handle, bones);
            }
            if (!ok) {
                bool log_failure = false;
                {
                    std::lock_guard<std::mutex> lock(mutex_);
                    if (!failed_) {
                        failed_ = true;
                        log_failure = true;
                    }
                    pose_.deviceIsConnected = false;
                    pose_.poseIsValid = false;
                    pose_.result = vr::TrackingResult_Uninitialized;
                }
                if (log_failure) log_fn(nullptr, 2, "UpdateSkeletonComponent failed for DangoFBT glove");
                pose.deviceIsConnected = false;
                pose.poseIsValid = false;
                pose.result = vr::TrackingResult_Uninitialized;
            } else {
                std::lock_guard<std::mutex> lock(mutex_);
                failed_ = false;
            }
        }
        publish_virtual_pose(id, pose);
    }

    const bool left_;
    const vr::EVRSkeletalTrackingLevel level_;
    std::mutex mutex_;
    vr::TrackedDeviceIndex_t id_ = vr::k_unTrackedDeviceIndexInvalid;
    vr::VRInputComponentHandle_t handle_ = vr::k_ulInvalidInputComponentHandle;
    vr::DriverPose_t pose_{};
    HandBones bones_{};
    bool failed_ = false;
    bool pending_publish_ = false;
};

struct StandaloneHand {
    std::array<std::unique_ptr<SkeletalHandDevice>, 2> devices;
    SkeletalHandDevice* active = nullptr;
    bool rejected[2]{};

    void withdraw() {
        if (active) active->update(nullptr, nullptr);
        active = nullptr;
        rejected[0] = rejected[1] = false;
    }

    void flush_pending() {
        if (active) active->flush_if_activated();
    }

    template <typename Host>
    void update(Host& host, uint8_t side, const CDriverPose* pose,
                const CBoneTransform* bones, uint16_t coverage) {
        const bool full = coverage == UINT16_MAX;
        auto& hand = devices[full];
        if (active && active != hand.get()) withdraw();
        if (rejected[full]) return;
        if (!hand) {
            hand = std::make_unique<SkeletalHandDevice>(side == 0, full);
            // TrackedDeviceAdded can activate the device synchronously.
            hand->update(pose, bones);
            const char* serial = side == 0
                ? (full ? "dangofbt://GLOVE_LEFT_FULL" : "dangofbt://GLOVE_LEFT")
                : (full ? "dangofbt://GLOVE_RIGHT_FULL" : "dangofbt://GLOVE_RIGHT");
            if (!host.TrackedDeviceAdded(serial, vr::TrackedDeviceClass_Controller, hand.get())) {
                log_fn(nullptr, 2, "SteamVR rejected DangoFBT glove registration");
                rejected[full] = true;
                hand.reset();
                return;
            }
            hand->flush_if_activated();
        } else {
            hand->update(pose, bones);
        }
        active = hand.get();
    }
};

class VirtualTrackerDevice final : public VirtualDevice {
public:
    VirtualTrackerDevice(uint8_t body_part, DangoFbtDriverRuntime* runtime, const char* model,
                         std::atomic<bool>* pending_replay_hint)
        : body_part_(body_part),
          runtime_(runtime),
          model_(model),
          pending_replay_hint_(pending_replay_hint) {}

    vr::TrackedDeviceIndex_t object_id() const {
        return object_id_.load(std::memory_order_acquire);
    }

    bool take_pending_activation_replay() {
        return pending_activation_replay_.exchange(false, std::memory_order_acq_rel);
    }

    vr::EVRInitError Activate(uint32_t unObjectId) override {
        reset_battery_cache();
        object_id_.store(unObjectId, std::memory_order_release);
        if (unObjectId < 64) {
            g_own_virtual_mask.fetch_or(1ULL << unObjectId, std::memory_order_acq_rel);
        }

        auto* props = vr::VRProperties();
        if (props != nullptr) {
            const vr::PropertyContainerHandle_t container =
                props->TrackedDeviceToPropertyContainer(unObjectId);
            props->SetStringProperty(container, vr::Prop_ManufacturerName_String, kManufacturer);
            props->SetStringProperty(container, vr::Prop_ModelNumber_String, kModelNumber);
            const char* model = nullptr;
            {
                std::lock_guard<std::mutex> lock(model_mutex_);
                model = model_;
            }
            props->SetStringProperty(container, vr::Prop_RenderModelName_String, model);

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

        pending_activation_replay_.store(true, std::memory_order_release);
        if (pending_replay_hint_ != nullptr) {
            pending_replay_hint_->store(true, std::memory_order_release);
        }
        return vr::VRInitError_None;
    }

    void Deactivate() override {
        pending_activation_replay_.store(false, std::memory_order_release);
        const auto prev = object_id_.exchange(
            vr::k_unTrackedDeviceIndexInvalid,
            std::memory_order_acq_rel);
        reset_battery_cache();
        if (prev < 64) {
            g_own_virtual_mask.fetch_and(~(1ULL << prev), std::memory_order_acq_rel);
        }
        dangofbt_driver_on_device_deactivated(runtime_, body_part_);
    }


    vr::DriverPose_t GetPose() override {
        CDriverPose raw{};
        dangofbt_driver_get_pose(runtime_, body_part_, &raw);
        return to_openvr_pose(raw);
    }

    vr::TrackedDeviceIndex_t update_model_if_changed(const char* model) {
        std::lock_guard<std::mutex> lock(model_mutex_);
        if (model == model_) return vr::k_unTrackedDeviceIndexInvalid;
        model_ = model;
        return object_id();
    }

    struct BatteryPropUpdate {
        vr::TrackedDeviceIndex_t object_id = vr::k_unTrackedDeviceIndexInvalid;
        bool set_provides = false;
        bool set_charging = false;
        bool set_pct = false;
        bool charging = false;
        float battery_pct = 0.0f;

        bool any() const {
            return object_id != vr::k_unTrackedDeviceIndexInvalid &&
                (set_provides || set_charging || set_pct);
        }
    };

    BatteryPropUpdate plan_battery_update(float battery_pct, bool charging) {
        BatteryPropUpdate update{};
        std::lock_guard<std::mutex> lock(battery_mutex_);
        const auto id = object_id();
        if (id == vr::k_unTrackedDeviceIndexInvalid) {
            return update;
        }
        update.object_id = id;
        if (!battery_provides_written_) {
            update.set_provides = true;
        }
        if (!battery_charging_written_ || charging != last_charging_) {
            update.set_charging = true;
            update.charging = charging;
        }
        if (!battery_pct_written_ || std::fabs(battery_pct - last_battery_pct_) >= 0.001f) {
            update.set_pct = true;
            update.battery_pct = battery_pct;
        }
        return update;
    }

    void commit_battery_update(const BatteryPropUpdate& applied) {
        if (!applied.any()) {
            return;
        }
        std::lock_guard<std::mutex> lock(battery_mutex_);
        if (object_id() != applied.object_id) {
            return;
        }
        if (applied.set_provides) {
            battery_provides_written_ = true;
        }
        if (applied.set_charging) {
            battery_charging_written_ = true;
            last_charging_ = applied.charging;
        }
        if (applied.set_pct) {
            battery_pct_written_ = true;
            last_battery_pct_ = applied.battery_pct;
        }
    }

    template <typename Props>
    static BatteryPropUpdate write_battery_props(Props* props, const BatteryPropUpdate& plan) {
        BatteryPropUpdate applied{};
        if (props == nullptr || !plan.any()) {
            return applied;
        }
        const auto container = props->TrackedDeviceToPropertyContainer(plan.object_id);
        if (container == vr::k_ulInvalidPropertyContainer) {
            return applied;
        }
        applied.object_id = plan.object_id;
        if (plan.set_provides &&
            props->SetBoolProperty(container, vr::Prop_DeviceProvidesBatteryStatus_Bool, true) ==
                vr::TrackedProp_Success) {
            applied.set_provides = true;
        }
        if (plan.set_charging &&
            props->SetBoolProperty(
                container, vr::Prop_DeviceIsCharging_Bool, plan.charging) ==
                vr::TrackedProp_Success) {
            applied.set_charging = true;
            applied.charging = plan.charging;
        }
        if (plan.set_pct &&
            props->SetFloatProperty(
                container, vr::Prop_DeviceBatteryPercentage_Float, plan.battery_pct) ==
                vr::TrackedProp_Success) {
            applied.set_pct = true;
            applied.battery_pct = plan.battery_pct;
        }
        return applied;
    }

    void reset_battery_cache() {
        std::lock_guard<std::mutex> lock(battery_mutex_);
        battery_provides_written_ = false;
        battery_charging_written_ = false;
        battery_pct_written_ = false;
        last_charging_ = false;
        last_battery_pct_ = -1.0f;
    }

    void set_object_id_for_test(vr::TrackedDeviceIndex_t id) {
        reset_battery_cache();
        object_id_.store(id, std::memory_order_release);
    }

private:
    uint8_t body_part_;
    DangoFbtDriverRuntime* runtime_;
    std::mutex model_mutex_;
    const char* model_;
    std::atomic<bool>* pending_replay_hint_ = nullptr;
    std::atomic<bool> pending_activation_replay_{false};
    std::atomic<vr::TrackedDeviceIndex_t> object_id_{vr::k_unTrackedDeviceIndexInvalid};
    std::mutex battery_mutex_;
    bool battery_provides_written_ = false;
    bool battery_charging_written_ = false;
    bool battery_pct_written_ = false;
    bool last_charging_ = false;
    float last_battery_pct_ = -1.0f;
};

class OpenVrProvider final : public vr::IServerTrackedDeviceProvider {
public:
    vr::EVRInitError Init(vr::IVRDriverContext* pDriverContext) override {
        VR_INIT_SERVER_DRIVER_CONTEXT(pDriverContext);
        init_native_hands(pDriverContext, vr::VRSettings());

        hmd_ready_ = false;
        CHostCallbacks callbacks{};
        callbacks.ctx = this;
        callbacks.log_fn = &log_fn;
        callbacks.add_virtual_tracker = &OpenVrProvider::cb_add_virtual_tracker;
        callbacks.update_virtual_pose = &OpenVrProvider::cb_update_virtual_pose;
        callbacks.update_skeletal_hand = &OpenVrProvider::cb_update_skeletal_hand;
        callbacks.update_virtual_battery = &OpenVrProvider::cb_update_virtual_battery;
        callbacks.update_tracker_models = &OpenVrProvider::cb_update_tracker_models;
        callbacks.get_raw_poses = &OpenVrProvider::cb_get_raw_poses;
        callbacks.get_device_meta = &OpenVrProvider::cb_get_device_meta;
        callbacks.get_chaperone_sources = &OpenVrProvider::cb_get_chaperone_sources;
        callbacks.submit_controller_pose = &OpenVrProvider::cb_submit_controller_pose;
        callbacks.sync_fallback_hook = &OpenVrProvider::cb_sync_fallback_hook;
        callbacks.get_controller_candidates = &OpenVrProvider::cb_get_controller_candidates;
        callbacks.sync_native_hands = &OpenVrProvider::cb_sync_native_hands;

        runtime_ = dangofbt_driver_init(&callbacks);
        if (runtime_ == nullptr) {
            cleanup_native_hands();
            VR_CLEANUP_SERVER_DRIVER_CONTEXT();
            return vr::VRInitError_Driver_Failed;
        }
        {
            std::unique_lock mailbox(g_mailbox_lifetime);
            g_runtime_ptr = runtime_;
        }
        candidate_scan_dirty_ = true;
        candidate_scan_countdown_ = 0;
        return vr::VRInitError_None;
    }

    void Cleanup() override {
        // Switch hook thunk to pure lock-free passthrough, drain any in-flight mailbox push
        // and native forward calls, restore the vtable slot if we are still top-of-chain,
        // and clear cached foreign host pointers.
        g_hook_accepting.store(false, std::memory_order_release);
        g_managed_mask.store(0, std::memory_order_release);
        g_suppress_native_mask.store(0, std::memory_order_release);
        g_intercept_loss_mask.store(0, std::memory_order_release);
        {
            // Rust frees the runtime below. Only mailbox writes borrow it, never OpenVR forwards.
            std::unique_lock mailbox(g_mailbox_lifetime);
            g_runtime_ptr = nullptr;
        }
        for (uint32_t i = 0; i < vr::k_unMaxTrackedDeviceCount; ++i) {
            if (!drain_atomic_counter(g_native_forward_inflight[i], kCleanupDrainTimeoutNs)) {
                log_fn(nullptr, 2, "Timed out draining in-flight native pose forwards during cleanup");
            }
            g_device_host[i].store(nullptr, std::memory_order_release);
        }
        g_native_seen_mask.store(0, std::memory_order_release);
        g_native_connected_mask.store(0, std::memory_order_release);
#if defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))
        try_restore_pose_hook();
#endif

        if (runtime_ != nullptr) {
            dangofbt_driver_cleanup(runtime_);
            runtime_ = nullptr;
        }
        cleanup_native_hands();
        for (auto& hand : hands_) hand.withdraw();
        {
            std::lock_guard<std::mutex> lock(devices_mutex_);
            devices_.clear();
            hands_ = {};
            controller_containers_ = {};
            models_ = {};
        }
        has_pending_activation_replays_.store(false, std::memory_order_release);
        g_own_virtual_mask.store(0, std::memory_order_release);
        cached_candidates_.clear();
        feeder_prop_cache_ = {};
        pending_slot_events_ = {};
        reference_dirty_ = true;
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
                if (event.eventType == vr::VREvent_ChaperoneDataHasChanged ||
                    event.eventType == vr::VREvent_ChaperoneUniverseHasChanged ||
                    event.eventType == vr::VREvent_SeatedZeroPoseReset ||
                    event.eventType == vr::VREvent_StandingZeroPoseReset ||
                    ((event.eventType == vr::VREvent_TrackedDeviceActivated ||
                      event.eventType == vr::VREvent_TrackedDeviceDeactivated) &&
                     event.trackedDeviceIndex == vr::k_unTrackedDeviceIndex_Hmd)) {
                    std::lock_guard<std::mutex> lock(feeder_event_mutex_);
                    reference_dirty_ = true;
                }
                if (event.eventType == vr::VREvent_TrackedDeviceActivated ||
                    event.eventType == vr::VREvent_TrackedDeviceDeactivated ||
                    event.eventType == vr::VREvent_TrackedDeviceRoleChanged) {
                    candidate_scan_dirty_ = true;
                    if (event.trackedDeviceIndex < vr::k_unMaxTrackedDeviceCount) {
                        std::lock_guard<std::mutex> lock(feeder_event_mutex_);
                        auto& pending = pending_slot_events_[event.trackedDeviceIndex];
                        if (pending != vr::VREvent_TrackedDeviceActivated) {
                            pending = event.eventType;
                        }
                    }
                    if (event.eventType == vr::VREvent_TrackedDeviceActivated &&
                        event.trackedDeviceIndex < vr::k_unMaxTrackedDeviceCount) {
                        const uint64_t bit = 1ULL << event.trackedDeviceIndex;
                        g_native_seen_mask.fetch_and(~bit, std::memory_order_acq_rel);
                        g_native_connected_mask.fetch_and(~bit, std::memory_order_acq_rel);
                    }
                    if (event.eventType == vr::VREvent_TrackedDeviceDeactivated &&
                        event.trackedDeviceIndex < vr::k_unMaxTrackedDeviceCount) {
                        auto& container = controller_containers_[event.trackedDeviceIndex];
                        if (confirmed_hands_) {
                            if (!container && props) {
                                container = props->TrackedDeviceToPropertyContainer(event.trackedDeviceIndex);
                            }
                            if (container) native_hands.detach(container);
                        }
                        container = vr::k_ulInvalidPropertyContainer;
                        const uint64_t bit = 1ULL << event.trackedDeviceIndex;
                        g_device_host[event.trackedDeviceIndex].store(
                            nullptr, std::memory_order_release);
                        const bool managed =
                            (g_managed_mask.load(std::memory_order_acquire) & bit) != 0;
                        if (managed) {
                            // Keep `g_native_seen_mask` set with `g_native_connected_mask` cleared so
                            // `refresh_controller_candidates` never trusts a fallback-tainted raw pose,
                            // and synthesize a native disconnect sample if the device deactivated
                            // without a final `TrackedDevicePoseUpdated(deviceIsConnected = false)`.
                            g_native_seen_mask.fetch_or(bit, std::memory_order_acq_rel);
                            g_native_connected_mask.fetch_and(~bit, std::memory_order_acq_rel);
                            if (runtime_ != nullptr) {
                                CFullDriverPose disc{};
                                disc.world_from_driver_rot_wxyz[0] = 1.0;
                                disc.driver_from_head_rot_wxyz[0] = 1.0;
                                disc.rot_wxyz[0] = 1.0;
                                disc.tracking_result =
                                    static_cast<int32_t>(vr::TrackingResult_Uninitialized);
                                disc.device_is_connected = 0;
                                disc.pose_is_valid = 0;
                                disc.is_deactivation_synthetic = 1;
                                dangofbt_driver_hook_native_pose(
                                    runtime_, event.trackedDeviceIndex, &disc);
                            }
                        } else {
                            g_native_seen_mask.fetch_and(~bit, std::memory_order_acq_rel);
                            g_native_connected_mask.fetch_and(~bit, std::memory_order_acq_rel);
                        }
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
                    candidate_scan_dirty_ = true;
                }
            }
        }
        if (has_pending_activation_replays_.exchange(false, std::memory_order_acq_rel) &&
            runtime_ != nullptr) {
            std::vector<uint8_t> activated_parts;
            {
                std::lock_guard<std::mutex> lock(devices_mutex_);
                for (auto& [part, device] : devices_) {
                    if (device->take_pending_activation_replay()) {
                        activated_parts.push_back(part);
                    }
                }
            }
            for (uint8_t part : activated_parts) {
                dangofbt_driver_on_device_activated(runtime_, part);
            }
        }
        for (auto& hand : hands_) {
            hand.flush_pending();
        }
        if (runtime_ != nullptr) {
            dangofbt_driver_run_frame(runtime_, hmd_ready_ ? 1 : 0);
        }
    }

    bool ShouldBlockStandbyMode() override {
        return false;
    }

    void EnterStandby() override {}
    void LeaveStandby() override {}

private:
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
            auto dev = std::make_unique<VirtualTrackerDevice>(
                body_part, self->runtime_, self->models_.for_part(body_part),
                &self->has_pending_activation_replays_);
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
        if (raw_ptr->take_pending_activation_replay()) {
            dangofbt_driver_on_device_activated(self->runtime_, body_part);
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
        publish_virtual_pose(object_id, to_openvr_pose(*pose));
    }

    template <typename Context, typename Settings>
    void init_native_hands(Context* context, Settings* settings) {
        vr::EVRSettingsError error = vr::VRSettingsError_None;
        const auto saved = settings->GetInt32(kSettingsSection, kNativeHandSides, &error);
        confirmed_hands_ = error == vr::VRSettingsError_None && saved >= 0 && saved <= 3 ? saved : 0;
        if (confirmed_hands_) start_native_hands(context);
    }

    void cleanup_native_hands() {
        if (confirmed_hands_) stop_native_hands(kCleanupDrainTimeoutNs);
        confirmed_hands_ = 0;
        missing_hands_ = 0;
        hand_targets_ = {};
    }

    vr::PropertyContainerHandle_t controller_container(uint8_t side, uint32_t index) const {
        if (index >= vr::k_unMaxTrackedDeviceCount || (g_own_virtual_mask.load() & (1ULL << index))) {
            return vr::k_ulInvalidPropertyContainer;
        }
        for (const auto& candidate : cached_candidates_) {
            if (candidate.device_index == index && candidate.side == side && candidate.connected) {
                return controller_containers_[index];
            }
        }
        return vr::k_ulInvalidPropertyContainer;
    }

    template <typename Context, typename Settings>
    uint8_t sync_native_hands(Context* context, Settings* settings, uint8_t configured,
                              std::array<uint32_t, 2> indices) {
        uint8_t confirmed = confirmed_hands_ & configured;
        for (uint8_t side = 0; side < 2; ++side) {
            const auto target = (configured & (1u << side))
                ? controller_container(side, indices[side]) : vr::k_ulInvalidPropertyContainer;
            if (target) confirmed |= 1u << side;
            if (hand_targets_[side] && hand_targets_[side] != target) {
                native_hands.route(side, vr::k_ulInvalidPropertyContainer, nullptr, 0);
            }
            hand_targets_[side] = target;
        }
        if (confirmed != confirmed_hands_) {
            if (!confirmed_hands_) start_native_hands(context);
            if (!confirmed) stop_native_hands(kRunFrameDrainTimeoutNs);
            confirmed_hands_ = confirmed;
            settings->SetInt32(kSettingsSection, kNativeHandSides, confirmed);
        }
        return confirmed ? native_hands.missing(hand_targets_) : 0;
    }

    static uint8_t cb_sync_native_hands(void* ctx, uint8_t configured, uint32_t left, uint32_t right) {
        auto* self = static_cast<OpenVrProvider*>(ctx);
        const auto missing = self->sync_native_hands(
            vr::VRDriverContext(), vr::VRSettings(), configured, {left, right});
        const auto newly_missing = missing & ~self->missing_hands_;
        self->missing_hands_ = missing;
        if (newly_missing & 1) log_fn(nullptr, 2, "Reconnect the left controller to register its skeleton");
        if (newly_missing & 2) log_fn(nullptr, 2, "Reconnect the right controller to register its skeleton");
        return missing;
    }

    static void cb_update_skeletal_hand(void* ctx, uint8_t side, const CDriverPose* pose,
        const CBoneTransform* bones, uint16_t coverage, uint32_t controller_index) {
        auto* self = static_cast<OpenVrProvider*>(ctx);
        if (!self || side >= self->hands_.size()) return;
        auto& hand = self->hands_[side];
        if (!pose || !bones || controller_index != vr::k_unTrackedDeviceIndexInvalid) {
            hand.withdraw();
            if (self->hand_targets_[side]) {
                const auto container = pose && bones
                    ? self->controller_container(side, controller_index) : vr::k_ulInvalidPropertyContainer;
                native_hands.route(side, container, bones, coverage);
            }
            return;
        }
        if (self->hand_targets_[side]) {
            native_hands.route(side, vr::k_ulInvalidPropertyContainer, nullptr, 0);
        }
        if (auto* host = vr::VRServerDriverHost()) hand.update(*host, side, pose, bones, coverage);
    }

    static void cb_submit_controller_pose(
        void* /*ctx*/,
        uint32_t device_index,
        const CFullDriverPose* pose) {
        if (pose == nullptr || device_index >= vr::k_unMaxTrackedDeviceCount) {
            return;
        }
        // Prefer the physical controller driver's own IVRServerDriverHost* captured by the hook;
        // fall back to our provider's host pointer only when no foreign host has been observed.
        vr::IVRServerDriverHost* target_host =
            g_device_host[device_index].load(std::memory_order_acquire);
        if (target_host == nullptr) {
            target_host = vr::VRServerDriverHost();
        }
        if (target_host == nullptr) {
            return;
        }
        const vr::DriverPose_t vr_pose = to_openvr_full_pose(*pose);
        const PoseUpdatedFn orig = g_orig_pose_updated.load(std::memory_order_acquire);
        if (orig != nullptr) {
            orig(target_host, device_index, vr_pose, sizeof(vr::DriverPose_t));
        } else {
            target_host->TrackedDevicePoseUpdated(device_index, vr_pose, sizeof(vr::DriverPose_t));
        }
    }

    static uint8_t cb_sync_fallback_hook(
        void* /*ctx*/,
        uint8_t arm_hook,
        int32_t left_device_index,
        int32_t right_device_index,
        uint8_t suppress_left,
        uint8_t suppress_right,
        uint8_t intercept_loss_left,
        uint8_t intercept_loss_right) {
        if (arm_hook == 0) {
            if (g_hook_accepting.load(std::memory_order_acquire) ||
                g_managed_mask.load(std::memory_order_acquire) != 0 ||
                g_suppress_native_mask.load(std::memory_order_acquire) != 0 ||
                g_intercept_loss_mask.load(std::memory_order_acquire) != 0 ||
                g_native_seen_mask.load(std::memory_order_acquire) != 0) {
                g_hook_accepting.store(false, std::memory_order_release);
                g_managed_mask.store(0, std::memory_order_release);
                g_suppress_native_mask.store(0, std::memory_order_release);
                g_intercept_loss_mask.store(0, std::memory_order_release);
                g_native_seen_mask.store(0, std::memory_order_release);
                g_native_connected_mask.store(0, std::memory_order_release);
            }
#if defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))
            if (g_hook_installed.load(std::memory_order_acquire)) try_restore_pose_hook();
#endif
            return kHookDisabled;
        }
#if defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))
        auto* host = vr::VRServerDriverHost();
        if (!ensure_pose_hook_installed(host)) {
            if (g_hook_accepting.load(std::memory_order_acquire) ||
                g_managed_mask.load(std::memory_order_acquire) != 0 ||
                g_suppress_native_mask.load(std::memory_order_acquire) != 0 ||
                g_intercept_loss_mask.load(std::memory_order_acquire) != 0 ||
                g_native_seen_mask.load(std::memory_order_acquire) != 0) {
                g_hook_accepting.store(false, std::memory_order_release);
                g_managed_mask.store(0, std::memory_order_release);
                g_suppress_native_mask.store(0, std::memory_order_release);
                g_intercept_loss_mask.store(0, std::memory_order_release);
                g_native_seen_mask.store(0, std::memory_order_release);
                g_native_connected_mask.store(0, std::memory_order_release);
            }
            return kHookInstallFailed;
        }
        const uint64_t own_mask = g_own_virtual_mask.load(std::memory_order_acquire);
        uint64_t managed = 0;
        uint64_t suppress = 0;
        uint64_t intercept = 0;
        if (left_device_index >= 0 && left_device_index < 64) {
            const uint64_t bit = 1ULL << static_cast<uint32_t>(left_device_index);
            managed |= bit;
            if (suppress_left != 0) {
                suppress |= bit;
            }
            if (intercept_loss_left != 0) {
                intercept |= bit;
            }
        }
        if (right_device_index >= 0 && right_device_index < 64) {
            const uint64_t bit = 1ULL << static_cast<uint32_t>(right_device_index);
            managed |= bit;
            if (suppress_right != 0) {
                suppress |= bit;
            }
            if (intercept_loss_right != 0) {
                intercept |= bit;
            }
        }
        // Never manage our own virtual tracker indices.
        managed &= ~own_mask;
        suppress &= managed;
        intercept &= managed;

        if (g_hook_accepting.load(std::memory_order_acquire) &&
            g_managed_mask.load(std::memory_order_acquire) == managed &&
            g_suppress_native_mask.load(std::memory_order_acquire) == suppress &&
            g_intercept_loss_mask.load(std::memory_order_acquire) == intercept) {
            return kHookActive;
        }

        const uint64_t prev_managed = g_managed_mask.exchange(managed, std::memory_order_acq_rel);
        const uint64_t prev_suppress =
            g_suppress_native_mask.exchange(suppress, std::memory_order_acq_rel);
        g_intercept_loss_mask.store(intercept, std::memory_order_release);
        g_hook_accepting.store(true, std::memory_order_release);

        // Drain any in-flight synchronous native forward for devices newly entering suppression
        // so the last native forward strictly precedes the first synthetic submission.
        const uint64_t newly_suppressed = suppress & ~prev_suppress;
        if (newly_suppressed != 0) {
            for (uint32_t i = 0; i < vr::k_unMaxTrackedDeviceCount; ++i) {
                if ((newly_suppressed & (1ULL << i)) != 0 &&
                    !drain_atomic_counter(g_native_forward_inflight[i], kRunFrameDrainTimeoutNs)) {
                    log_fn(nullptr, 2, "Timed out draining native pose forward on RunFrame");
                }
            }
        }
        // Clear cached foreign host pointers and pre-hook masks for devices no longer managed.
        const uint64_t dropped = prev_managed & ~managed;
        if (dropped != 0) {
            g_native_seen_mask.fetch_and(~dropped, std::memory_order_acq_rel);
            g_native_connected_mask.fetch_and(~dropped, std::memory_order_acq_rel);
            for (uint32_t i = 0; i < vr::k_unMaxTrackedDeviceCount; ++i) {
                if ((dropped & (1ULL << i)) != 0) {
                    g_device_host[i].store(nullptr, std::memory_order_release);
                }
            }
        }
        return kHookActive;
#else
        (void)left_device_index;
        (void)right_device_index;
        (void)suppress_left;
        (void)suppress_right;
        (void)intercept_loss_left;
        (void)intercept_loss_right;
        if (g_hook_accepting.load(std::memory_order_acquire) ||
            g_managed_mask.load(std::memory_order_acquire) != 0 ||
            g_suppress_native_mask.load(std::memory_order_acquire) != 0 ||
            g_intercept_loss_mask.load(std::memory_order_acquire) != 0) {
            g_hook_accepting.store(false, std::memory_order_release);
            g_managed_mask.store(0, std::memory_order_release);
            g_suppress_native_mask.store(0, std::memory_order_release);
            g_intercept_loss_mask.store(0, std::memory_order_release);
        }
        return kHookRuntimeUnsupported;
#endif
    }

    struct CachedCandidate {
        uint8_t side;
        uint8_t connected;
        uint32_t device_index;
        std::string serial;

        bool connection_changed(uint64_t seen, uint64_t online) const {
            const uint64_t bit = 1ULL << device_index;
            return (seen & bit) && ((online & bit) != 0) != (connected != 0);
        }
    };

    void refresh_controller_candidates() {
        auto* host = vr::VRServerDriverHost();
        auto* props = vr::VRProperties();
        if (host == nullptr || props == nullptr) {
            cached_candidates_.clear();
            return;
        }

        std::array<vr::TrackedDevicePose_t, vr::k_unMaxTrackedDeviceCount> poses{};
        host->GetRawTrackedDevicePoses(0.0f, poses.data(), static_cast<uint32_t>(poses.size()));
        const uint64_t own_mask = g_own_virtual_mask.load(std::memory_order_acquire);

        CachedCandidate best[2]{};
        bool has_best[2] = {false, false};

        for (uint32_t index = 0; index < vr::k_unMaxTrackedDeviceCount; ++index) {
            if ((own_mask & (1ULL << index)) != 0) {
                continue;
            }
            const auto container = props->TrackedDeviceToPropertyContainer(index);
            if (container == vr::k_ulInvalidPropertyContainer) {
                continue;
            }
            vr::ETrackedPropertyError err = vr::TrackedProp_Success;
            const int32_t dev_class =
                props->GetInt32Property(container, vr::Prop_DeviceClass_Int32, &err);
            if (err != vr::TrackedProp_Success ||
                dev_class != vr::TrackedDeviceClass_Controller) {
                continue;
            }
            controller_containers_[index] = container;
            const std::string tracking_system =
                props->GetStringProperty(container, vr::Prop_TrackingSystemName_String, &err);
            if (err == vr::TrackedProp_Success &&
                is_blacklisted_controller_system(tracking_system)) {
                continue;
            }
            const int32_t role_hint =
                props->GetInt32Property(container, vr::Prop_ControllerRoleHint_Int32, &err);
            if (err != vr::TrackedProp_Success) {
                continue;
            }
            uint8_t side = 2;
            if (role_hint == vr::TrackedControllerRole_LeftHand) {
                side = 0;
            } else if (role_hint == vr::TrackedControllerRole_RightHand) {
                side = 1;
            } else {
                continue;
            }
            const std::string serial =
                props->GetStringProperty(container, vr::Prop_SerialNumber_String, &err);
            if (err != vr::TrackedProp_Success || serial.empty()) {
                continue;
            }
            const uint64_t bit = 1ULL << index;
            // Rank duplicate role controllers by native pre-hook connectivity when available so
            // an overridden sleeping controller cannot outrank a newly connected physical device.
            const uint8_t connected =
                ((g_native_seen_mask.load(std::memory_order_acquire) & bit) != 0)
                    ? (((g_native_connected_mask.load(std::memory_order_acquire) & bit) != 0) ? 1
                                                                                              : 0)
                    : (poses[index].bDeviceIsConnected ? 1 : 0);
            // Prefer connected controller over disconnected duplicate for the same hand role.
            if (!has_best[side] || (connected != 0 && best[side].connected == 0)) {
                best[side] = CachedCandidate{side, connected, index, serial};
                has_best[side] = true;
            }
        }

        cached_candidates_.clear();
        for (int side = 0; side < 2; ++side) {
            if (has_best[side]) {
                cached_candidates_.push_back(std::move(best[side]));
            }
        }
    }

    static void cb_get_controller_candidates(
        void* ctx,
        void (*cb)(void* user_data, const CControllerCandidate* candidates, uint32_t count),
        void* user_data) {
        auto* self = static_cast<OpenVrProvider*>(ctx);
        if (self == nullptr || cb == nullptr) {
            return;
        }
        // Wireless sleep and wake can change connectivity without a device activation event.
        const auto seen = g_native_seen_mask.load(std::memory_order_acquire);
        if (seen) {
            const auto online = g_native_connected_mask.load(std::memory_order_acquire);
            for (const auto& c : self->cached_candidates_) {
                if (c.connection_changed(seen, online)) self->candidate_scan_dirty_ = true;
            }
        }
        if (self->candidate_scan_dirty_ || self->candidate_scan_countdown_ == 0) {
            self->refresh_controller_candidates();
            self->candidate_scan_dirty_ = false;
            self->candidate_scan_countdown_ = 30;
        } else {
            --self->candidate_scan_countdown_;
        }
        if (self->cached_candidates_.empty()) {
            return;
        }
        CControllerCandidate out[2]{};
        uint32_t count = 0;
        for (const auto& c : self->cached_candidates_) {
            if (count >= 2) {
                break;
            }
            out[count].side = c.side;
            out[count].connected = c.connected;
            out[count].device_index = c.device_index;
            out[count].serial = c.serial.c_str();
            ++count;
        }
        cb(user_data, out, count);
    }

    static void cb_update_tracker_models(void* ctx, uint64_t wifi, uint64_t hid) {
        auto* self = static_cast<OpenVrProvider*>(ctx);
        std::vector<std::pair<vr::TrackedDeviceIndex_t, const char*>> updates;
        {
            std::lock_guard<std::mutex> lock(self->devices_mutex_);
            self->models_ = {wifi, hid};
            for (auto& [part, device] : self->devices_) {
                const char* model = self->models_.for_part(part);
                const auto id = device->update_model_if_changed(model);
                if (id != vr::k_unTrackedDeviceIndexInvalid) {
                    updates.emplace_back(id, model);
                }
            }
        }
        if (!updates.empty()) {
            if (auto* props = vr::VRProperties(); props != nullptr) {
                for (const auto& [id, model] : updates) {
                    const auto container = props->TrackedDeviceToPropertyContainer(id);
                    if (container != vr::k_ulInvalidPropertyContainer) {
                        props->SetStringProperty(container, vr::Prop_RenderModelName_String, model);
                    }
                }
            }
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
        auto* props = vr::VRProperties();
        if (props == nullptr) {
            return;
        }
        VirtualTrackerDevice::BatteryPropUpdate plan{};
        {
            std::lock_guard<std::mutex> lock(self->devices_mutex_);
            auto it = self->devices_.find(body_part);
            if (it == self->devices_.end()) {
                return;
            }
            plan = it->second->plan_battery_update(battery_pct, charging != 0);
        }
        if (!plan.any()) {
            return;
        }
        const auto applied = VirtualTrackerDevice::write_battery_props(props, plan);
        if (!applied.any()) {
            return;
        }
        std::lock_guard<std::mutex> lock(self->devices_mutex_);
        auto it = self->devices_.find(body_part);
        if (it != self->devices_.end()) {
            it->second->commit_battery_update(applied);
        }
    }

    static uint32_t cb_get_raw_poses(
        void* ctx,
        CFeederPoseSample* out_poses,
        uint32_t max_count,
        uint64_t* out_universe_id,
        uint8_t* out_has_universe) {
        if (out_has_universe != nullptr) {
            *out_has_universe = 0;
        }
        auto* self = static_cast<OpenVrProvider*>(ctx);
        if (self == nullptr || out_poses == nullptr || max_count == 0) {
            return 0;
        }
        auto* host = vr::VRServerDriverHost();
        auto* props = vr::VRProperties();
        if (host == nullptr || props == nullptr) {
            return 0;
        }

        // Apply events before taking the snapshot. RunFrame never waits for OpenVR property I/O.
        {
            std::lock_guard<std::mutex> lock(self->feeder_event_mutex_);
            if (self->reference_dirty_) {
                self->reference_dirty_ = false;
                ++self->reference_generation_;
                self->universe_cached_ = false;
                self->last_universe_poll_ns_ = 0;
            }
            for (uint32_t i = 0; i < vr::k_unMaxTrackedDeviceCount; ++i) {
                auto& event = self->pending_slot_events_[i];
                if (event != 0) {
                    invalidate_feeder_slot_on_event(self->feeder_prop_cache_[i], event);
                    event = 0;
                }
            }
        }
        std::array<vr::TrackedDevicePose_t, vr::k_unMaxTrackedDeviceCount> poses{};
        host->GetRawTrackedDevicePoses(0.0f, poses.data(), static_cast<uint32_t>(poses.size()));
        const uint64_t now_ns = monotonic_now_ns();
        const uint64_t own_mask = g_own_virtual_mask.load(std::memory_order_acquire);
        constexpr uint64_t kBatteryPollIntervalNs = 1000ULL * 1000ULL * 1000ULL;
        constexpr uint64_t kUniversePollIntervalNs = 250ULL * 1000ULL * 1000ULL;

        if (self->last_universe_poll_ns_ == 0 ||
            now_ns - self->last_universe_poll_ns_ >= kUniversePollIntervalNs) {
            self->last_universe_poll_ns_ = now_ns;
            const auto hmd_container =
                props->TrackedDeviceToPropertyContainer(vr::k_unTrackedDeviceIndex_Hmd);
            if (hmd_container != vr::k_ulInvalidPropertyContainer) {
                vr::ETrackedPropertyError err = vr::TrackedProp_Success;
                const uint64_t uni = props->GetUint64Property(
                    hmd_container, vr::Prop_CurrentUniverseId_Uint64, &err);
                if (err == vr::TrackedProp_Success) {
                    self->cached_universe_id_ = uni;
                    self->universe_cached_ = true;
                }
            }
        }
        if (self->universe_cached_ && out_universe_id != nullptr && out_has_universe != nullptr) {
            *out_universe_id = self->cached_universe_id_;
            *out_has_universe = 1;
        }

        uint32_t written = 0;
        const uint32_t limit =
            max_count < vr::k_unMaxTrackedDeviceCount ? max_count : vr::k_unMaxTrackedDeviceCount;
        for (uint32_t index = 0; index < limit; ++index) {
            if ((own_mask & (1ULL << index)) != 0) {
                continue;
            }
            const vr::TrackedDevicePose_t& p = poses[index];
            FeederSlotPropCache& slot_cache = self->feeder_prop_cache_[index];
            const bool emit_sample = prepare_feeder_slot_for_raw_pose(
                slot_cache,
                p.bDeviceIsConnected,
                now_ns,
                [&]() { return props->TrackedDeviceToPropertyContainer(index); },
                [&](vr::PropertyContainerHandle_t c) {
                    return props->GetInt32Property(c, vr::Prop_DeviceClass_Int32);
                });
            if (!emit_sample) {
                continue;
            }
            const auto container = slot_cache.container;
            CFeederPoseSample sample{};
            sample.device_index = index;
            sample.device_class = slot_cache.device_class;
            sample.tracking_result = static_cast<int32_t>(p.eTrackingResult);
            sample.retrieved_at_ns = now_ns;
            sample.reference_generation = self->reference_generation_;
            sample.device_is_connected = p.bDeviceIsConnected ? 1 : 0;
            sample.pose_is_valid = p.bPoseIsValid ? 1 : 0;
            if (p.bDeviceIsConnected) {
                if (!slot_cache.battery_checked) {
                    slot_cache.battery_checked = true;
                    slot_cache.provides_battery = props->GetBoolProperty(
                        container, vr::Prop_DeviceProvidesBatteryStatus_Bool);
                }
                if (slot_cache.provides_battery &&
                    (slot_cache.last_battery_poll_ns == 0 ||
                     now_ns - slot_cache.last_battery_poll_ns >= kBatteryPollIntervalNs)) {
                    slot_cache.last_battery_poll_ns = now_ns;
                    slot_cache.is_charging = props->GetBoolProperty(
                        container, vr::Prop_DeviceIsCharging_Bool);
                    slot_cache.battery_percentage = props->GetFloatProperty(
                        container, vr::Prop_DeviceBatteryPercentage_Float);
                }
                if (slot_cache.provides_battery) {
                    sample.has_battery = 1;
                    sample.is_charging = slot_cache.is_charging ? 1 : 0;
                    sample.battery_percentage = slot_cache.battery_percentage;
                }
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

    static std::string render_model_path(std::string model) {
        auto* resources = vr::VRResources();
        if (resources == nullptr || model.empty()) {
            return {};
        }
        std::replace(model.begin(), model.end(), '\\', '/');
        if (model.size() < 5 || model.compare(model.size() - 5, 5, ".json") != 0) {
            const auto separator = model.find_last_of("/}");
            const auto name_start = separator == std::string::npos ? 0 : separator + 1;
            const auto name_size = model.size() - name_start;
            model.push_back('/');
            model.append(model, name_start, name_size);
            model += ".json";
        }
        char path[4096]{};
        const auto size = resources->GetResourceFullPath(
            model.c_str(), "rendermodels", path, sizeof(path));
        return size > 0 && size <= sizeof(path) ? std::string(path) : std::string{};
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

        std::string model_path;
        if (device_class == vr::TrackedDeviceClass_Controller &&
            (controller_role_hint == vr::TrackedControllerRole_LeftHand ||
             controller_role_hint == vr::TrackedControllerRole_RightHand) &&
            !is_blacklisted_controller_system(tracking_system)) {
            model_path = render_model_path(
                props->GetStringProperty(container, vr::Prop_RenderModelName_String, &err));
        }

        CFeederDeviceMeta meta{};
        meta.device_index = device_index;
        meta.device_class = device_class;
        meta.controller_role_hint = controller_role_hint;
        meta.tracking_system = tracking_system.c_str();
        meta.serial = serial.c_str();
        meta.model = model.c_str();
        meta.manufacturer = manufacturer.c_str();
        meta.controller_type = controller_type.c_str();
        meta.render_model_path = model_path.empty() ? nullptr : model_path.c_str();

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

    struct FeederSlotPropCache {
        vr::PropertyContainerHandle_t container = vr::k_ulInvalidPropertyContainer;
        int32_t device_class = vr::TrackedDeviceClass_Invalid;
        bool ever_connected = false;
        bool last_connected = false;
        bool battery_checked = false;
        bool provides_battery = false;
        bool is_charging = false;
        float battery_percentage = 0.0f;
        uint64_t last_battery_poll_ns = 0;
        uint64_t retry_prop_after_ns = 0;
    };

    static constexpr uint64_t kFeederPropRetryIntervalNs = 500ULL * 1000ULL * 1000ULL;

    static void invalidate_feeder_slot_on_event(
        FeederSlotPropCache& slot_cache,
        uint32_t event_type) {
        const bool had_connected = slot_cache.ever_connected;
        const int32_t prev_class = slot_cache.device_class;
        slot_cache = FeederSlotPropCache{};
        slot_cache.ever_connected = had_connected;
        // Preserve known `device_class` across deactivation/role events so `cb_get_raw_poses`
        // always emits the `device_is_connected = 0` transition even if OpenVR tears down the
        // property container immediately on `VREvent_TrackedDeviceDeactivated`.
        if (event_type != vr::VREvent_TrackedDeviceActivated) {
            slot_cache.device_class = prev_class;
        }
    }

    template <typename QueryContainerFn, typename QueryClassFn>
    static bool prepare_feeder_slot_for_raw_pose(
        FeederSlotPropCache& slot_cache,
        bool is_connected,
        uint64_t now_ns,
        QueryContainerFn&& query_container,
        QueryClassFn&& query_class) {
        if (!is_connected && !slot_cache.ever_connected) {
            slot_cache.retry_prop_after_ns = 0;
            return false;
        }
        if (is_connected) {
            const bool reconnected = !slot_cache.last_connected;
            if (slot_cache.container == vr::k_ulInvalidPropertyContainer ||
                slot_cache.device_class == vr::TrackedDeviceClass_Invalid ||
                reconnected) {
                if (!reconnected &&
                    (slot_cache.container == vr::k_ulInvalidPropertyContainer ||
                     slot_cache.device_class == vr::TrackedDeviceClass_Invalid) &&
                    slot_cache.retry_prop_after_ns != 0 &&
                    now_ns < slot_cache.retry_prop_after_ns) {
                    return false;
                }
                const vr::PropertyContainerHandle_t container = query_container();
                if (container == vr::k_ulInvalidPropertyContainer) {
                    const bool had_connected = slot_cache.ever_connected;
                    const int32_t prev_class = slot_cache.device_class;
                    slot_cache = FeederSlotPropCache{};
                    slot_cache.ever_connected = had_connected;
                    slot_cache.device_class = prev_class;
                    slot_cache.last_connected = true;
                    slot_cache.retry_prop_after_ns = now_ns + kFeederPropRetryIntervalNs;
                    return false;
                }
                if (slot_cache.container != container ||
                    slot_cache.device_class == vr::TrackedDeviceClass_Invalid) {
                    const bool had_connected = slot_cache.ever_connected;
                    slot_cache = FeederSlotPropCache{};
                    slot_cache.ever_connected = had_connected;
                    slot_cache.container = container;
                    slot_cache.device_class = query_class(container);
                }
                slot_cache.last_connected = true;
            }
            if (slot_cache.device_class == vr::TrackedDeviceClass_Invalid) {
                slot_cache.retry_prop_after_ns = now_ns + kFeederPropRetryIntervalNs;
                return false;
            }
            slot_cache.retry_prop_after_ns = 0;
            slot_cache.ever_connected = true;
            return true;
        }

        slot_cache.last_connected = false;
        if (slot_cache.device_class == vr::TrackedDeviceClass_Invalid) {
            if (slot_cache.retry_prop_after_ns != 0 && now_ns < slot_cache.retry_prop_after_ns) {
                return false;
            }
            const vr::PropertyContainerHandle_t container = query_container();
            if (container != vr::k_ulInvalidPropertyContainer) {
                slot_cache.container = container;
                slot_cache.device_class = query_class(container);
            }
            if (slot_cache.device_class == vr::TrackedDeviceClass_Invalid) {
                slot_cache.retry_prop_after_ns = now_ns + kFeederPropRetryIntervalNs;
            } else {
                slot_cache.retry_prop_after_ns = 0;
            }
        } else {
            slot_cache.retry_prop_after_ns = 0;
        }
        return slot_cache.device_class != vr::TrackedDeviceClass_Invalid;
    }

  public:
#if defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))
    static int test_native_hook_lifecycle() {
        struct Settings {
            int32_t saved = 0;
            int writes = 0;
            int32_t GetInt32(const char*, const char*, vr::EVRSettingsError* error) {
                *error = vr::VRSettingsError_None;
                return saved;
            }
            void SetInt32(const char*, const char*, int32_t sides) {
                saved = sides;
                ++writes;
            }
        } settings;
        struct Input {
            void** table;
            float thumb = 0;
            void* GetGenericInterface(const char*, vr::EVRInitError* error) {
                *error = vr::VRInitError_None;
                return this;
            }
        };
        CreateSkeletonFn create = [](void*, vr::PropertyContainerHandle_t container, const char*,
            const char*, const char*, vr::EVRSkeletalTrackingLevel, const vr::VRBoneTransform_t*,
            uint32_t, vr::VRInputComponentHandle_t* handle) {
            *handle = container;
            return vr::VRInputError_None;
        };
        UpdateSkeletonFn update = [](void* ctx, vr::VRInputComponentHandle_t,
            vr::EVRSkeletalMotionRange, const vr::VRBoneTransform_t* bones, uint32_t) {
            static_cast<Input*>(ctx)->thumb = bones[2].orientation.z;
            return vr::VRInputError_None;
        };
        void* slots[7]{};
        slots[5] = reinterpret_cast<void*>(create);
        slots[6] = reinterpret_cast<void*>(update);
        Input input{slots};
        auto restored = [&] {
            return slots[5] == reinterpret_cast<void*>(create) &&
                   slots[6] == reinterpret_cast<void*>(update);
        };
        auto register_left = [&] {
            vr::VRInputComponentHandle_t handle = 0;
            return reinterpret_cast<CreateSkeletonFn>(slots[5])(
                &input, 10, "/input/skeleton/left", "/skeleton/hand/left", "/pose/raw",
                vr::VRSkeletalTracking_Estimated, nullptr, 0, &handle) == vr::VRInputError_None;
        };
        OpenVrProvider provider;
        provider.cached_candidates_ = {{0, 0, 1, "left"}, {1, 1, 2, "right"}};
        provider.controller_containers_[1] = 10;
        provider.controller_containers_[2] = 20;
        auto sync = [&](uint8_t configured, uint32_t left = 1) {
            return provider.sync_native_hands(&input, &settings, configured, {left, 2});
        };
        provider.init_native_hands(&input, &settings);
        if (sync(0) || sync(1) || sync(1, 2) || !restored() || settings.writes) return 1;
        provider.cached_candidates_[0].connected = 1;
        if (!register_left() || sync(1) != 1 || restored() || settings.saved != 1) return 2;
        if (!register_left() || sync(1) || settings.writes != 1) return 3;
        provider.cached_candidates_[0].connected = 0;
        if (sync(1) || restored() || settings.writes != 1) return 4;
        provider.cleanup_native_hands();
        if (!restored() || settings.saved != 1) return 5;

        provider.init_native_hands(&input, &settings);
        if (!register_left()) return 6;
        provider.cached_candidates_[0].connected = 1;
        if (sync(3) != 2 || settings.saved != 3) return 7;
        HandBones bones{};
        for (auto& bone : bones) {
            bone.orientation.w = 1;
            bone.position.v[3] = 1;
        }
        reinterpret_cast<UpdateSkeletonFn>(slots[6])(
            &input, 10, vr::VRSkeletalMotionRange_WithController, bones.data(), 31);
        std::array<CBoneTransform, 31> measured;
        std::memcpy(measured.data(), bones.data(), sizeof(bones));
        measured[2].orientation_wxyz[0] = 0.8f;
        measured[2].orientation_wxyz[3] = 0.6f;
        CDriverPose pose{};
        cb_update_skeletal_hand(&provider, 0, &pose, measured.data(), 1, 1);
        if (std::abs(input.thumb - 0.6f) > 0.0001f) return 8;
        if (sync(2) != 2 || input.thumb != 0 || restored() || settings.saved != 2) return 9;
        if (sync(0) || !restored() || settings.saved || settings.writes != 4) return 10;

        PoseUpdatedFn pose_fn = [](vr::IVRServerDriverHost*, uint32_t, const vr::DriverPose_t&, uint32_t) {};
        slots[1] = reinterpret_cast<void*>(pose_fn);
        auto* host = reinterpret_cast<vr::IVRServerDriverHost*>(&input);
        if (!ensure_pose_hook_installed(host)) return 11;
        auto* hook = slots[1];
        if (hook == reinterpret_cast<void*>(pose_fn)) return 12;
        auto disable = [&] { cb_sync_fallback_hook(&provider, 0, -1, -1, 0, 0, 0, 0); };
        slots[1] = slots[5];
        disable();
        if (slots[1] != slots[5]) return 13;
        slots[1] = hook;
        disable();
        if (slots[1] != reinterpret_cast<void*>(pose_fn)) return 14;
        g_orig_pose_updated.store(nullptr, std::memory_order_release);
        return 0;
    }
#endif

    static int test_feeder_slot_deactivation() {
        FeederSlotPropCache slot{};
        int prop_calls = 0;
        uint64_t now_ns = 1000ULL * 1000ULL * 1000ULL;

        // 1. Never-connected slot must be skipped with zero VRProperties queries.
        if (prepare_feeder_slot_for_raw_pose(
                slot,
                false,
                now_ns,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++prop_calls;
                    return 10;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    ++prop_calls;
                    return vr::TrackedDeviceClass_Controller;
                })) {
            return 1;
        }
        if (prop_calls != 0) {
            return 2;
        }

        // 2. Controller connects and reports valid pose.
        if (!prepare_feeder_slot_for_raw_pose(
                slot,
                true,
                now_ns,
                [&]() -> vr::PropertyContainerHandle_t { return 42; },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    return vr::TrackedDeviceClass_Controller;
                })) {
            return 3;
        }
        if (!slot.ever_connected || slot.device_class != vr::TrackedDeviceClass_Controller) {
            return 4;
        }
        slot.battery_checked = true;

        // 3. `RunFrame` processes `VREvent_TrackedDeviceDeactivated` BEFORE `cb_get_raw_poses` runs,
        //    and OpenVR invalidates the property container (`k_ulInvalidPropertyContainer`).
        //    `prepare_feeder_slot_for_raw_pose` MUST still emit the `device_is_connected = false` sample!
        invalidate_feeder_slot_on_event(slot, vr::VREvent_TrackedDeviceDeactivated);
        if (!prepare_feeder_slot_for_raw_pose(
                slot,
                false,
                now_ns,
                [&]() -> vr::PropertyContainerHandle_t { return vr::k_ulInvalidPropertyContainer; },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    return vr::TrackedDeviceClass_Invalid;
                })) {
            return 5;
        }
        if (slot.device_class != vr::TrackedDeviceClass_Controller || !slot.ever_connected) {
            return 6;
        }

        // 4. Subsequent `VREvent_TrackedDeviceActivated` re-probes `device_class` and battery capability.
        invalidate_feeder_slot_on_event(slot, vr::VREvent_TrackedDeviceActivated);
        if (!prepare_feeder_slot_for_raw_pose(
                slot,
                true,
                now_ns,
                [&]() -> vr::PropertyContainerHandle_t { return 77; },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    return vr::TrackedDeviceClass_GenericTracker;
                })) {
            return 7;
        }
        if (slot.device_class != vr::TrackedDeviceClass_GenericTracker || slot.battery_checked) {
            return 8;
        }

        // 5. Invalid container / invalid device class backs off for 500 ms and resets on device events.
        FeederSlotPropCache failing{};
        int container_calls = 0;
        int class_calls = 0;
        if (prepare_feeder_slot_for_raw_pose(
                failing,
                true,
                now_ns,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++container_calls;
                    return vr::k_ulInvalidPropertyContainer;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    ++class_calls;
                    return vr::TrackedDeviceClass_Invalid;
                })) {
            return 11;
        }
        if (prepare_feeder_slot_for_raw_pose(
                failing,
                true,
                now_ns + 100ULL * 1000ULL * 1000ULL,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++container_calls;
                    return 88;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    ++class_calls;
                    return vr::TrackedDeviceClass_GenericTracker;
                })) {
            return 12;
        }
        if (container_calls != 1 || class_calls != 0) {
            return 13;
        }
        if (prepare_feeder_slot_for_raw_pose(
                failing,
                true,
                now_ns + kFeederPropRetryIntervalNs,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++container_calls;
                    return 88;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    ++class_calls;
                    return vr::TrackedDeviceClass_Invalid;
                })) {
            return 14;
        }
        if (prepare_feeder_slot_for_raw_pose(
                failing,
                true,
                now_ns + kFeederPropRetryIntervalNs + 100ULL * 1000ULL * 1000ULL,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++container_calls;
                    return 88;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    ++class_calls;
                    return vr::TrackedDeviceClass_GenericTracker;
                })) {
            return 15;
        }
        if (container_calls != 2 || class_calls != 1) {
            return 16;
        }
        invalidate_feeder_slot_on_event(failing, vr::VREvent_TrackedDeviceActivated);
        if (!prepare_feeder_slot_for_raw_pose(
                failing,
                true,
                now_ns + kFeederPropRetryIntervalNs + 100ULL * 1000ULL * 1000ULL,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++container_calls;
                    return 88;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    ++class_calls;
                    return vr::TrackedDeviceClass_GenericTracker;
                })) {
            return 17;
        }
        if (container_calls != 3 || class_calls != 2) {
            return 18;
        }

        // 6. Previously connected slot failing container lookup recovers immediately on
        //    disconnect -> reconnect within 500 ms without waiting out stale backoff.
        FeederSlotPropCache reconnect{};
        int reconnect_calls = 0;
        if (!prepare_feeder_slot_for_raw_pose(
                reconnect,
                true,
                now_ns,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++reconnect_calls;
                    return 91;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    return vr::TrackedDeviceClass_Controller;
                })) {
            return 19;
        }
        // Simulate property container temporarily vanishing while connected (e.g. after role event).
        invalidate_feeder_slot_on_event(reconnect, vr::VREvent_TrackedDeviceRoleChanged);
        if (prepare_feeder_slot_for_raw_pose(
                reconnect,
                true,
                now_ns + 10ULL * 1000ULL * 1000ULL,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++reconnect_calls;
                    return vr::k_ulInvalidPropertyContainer;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    return vr::TrackedDeviceClass_Invalid;
                })) {
            return 20;
        }
        // Still connected within 500 ms stays backed off.
        if (prepare_feeder_slot_for_raw_pose(
                reconnect,
                true,
                now_ns + 50ULL * 1000ULL * 1000ULL,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++reconnect_calls;
                    return 92;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    return vr::TrackedDeviceClass_Controller;
                })) {
            return 21;
        }
        if (reconnect_calls != 2) {
            return 22;
        }
        // Disconnect emits sample and clears stale backoff; reconnect at 200 ms probes immediately.
        if (!prepare_feeder_slot_for_raw_pose(
                reconnect,
                false,
                now_ns + 100ULL * 1000ULL * 1000ULL,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++reconnect_calls;
                    return vr::k_ulInvalidPropertyContainer;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    return vr::TrackedDeviceClass_Invalid;
                })) {
            return 23;
        }
        if (!prepare_feeder_slot_for_raw_pose(
                reconnect,
                true,
                now_ns + 200ULL * 1000ULL * 1000ULL,
                [&]() -> vr::PropertyContainerHandle_t {
                    ++reconnect_calls;
                    return 92;
                },
                [&](vr::PropertyContainerHandle_t) -> int32_t {
                    return vr::TrackedDeviceClass_Controller;
                })) {
            return 24;
        }
        if (reconnect_calls != 3 || reconnect.container != 92) {
            return 25;
        }

        CachedCandidate left{0, 1, 3, "left"};
        const uint64_t bit = 1ULL << left.device_index;
        if (!left.connection_changed(bit, 0) || left.connection_changed(bit, bit) ||
            left.connection_changed(1, 0)) return 9;
        left.connected = 0;
        if (!left.connection_changed(bit, bit) || left.connection_changed(bit, 0)) return 10;
        return 0;
    }

  private:

    DangoFbtDriverRuntime* runtime_ = nullptr;
    uint8_t confirmed_hands_ = 0;
    uint8_t missing_hands_ = 0;
    std::array<vr::PropertyContainerHandle_t, 2> hand_targets_{};
    bool hmd_ready_ = false;
    bool candidate_scan_dirty_ = true;
    uint32_t candidate_scan_countdown_ = 0;
    std::vector<CachedCandidate> cached_candidates_;
    std::mutex feeder_event_mutex_;
    std::array<uint32_t, vr::k_unMaxTrackedDeviceCount> pending_slot_events_{};
    bool reference_dirty_ = true;
    std::array<FeederSlotPropCache, vr::k_unMaxTrackedDeviceCount> feeder_prop_cache_{};
    bool universe_cached_ = false;
    uint64_t cached_universe_id_ = 0;
    uint64_t last_universe_poll_ns_ = 0;
    uint64_t reference_generation_ = 0;
    std::mutex devices_mutex_;
    std::atomic<bool> has_pending_activation_replays_{false};
    TrackerModels models_;
    std::unordered_map<uint8_t, std::unique_ptr<VirtualTrackerDevice>> devices_;
    std::array<StandaloneHand, 2> hands_;
    std::array<vr::PropertyContainerHandle_t, vr::k_unMaxTrackedDeviceCount> controller_containers_{};
};

OpenVrProvider& global_provider() {
    static OpenVrProvider instance;
    return instance;
}

}  // namespace

extern "C" const char* adapter_test_render_model(uint8_t part, uint64_t wifi, uint64_t hid) {
    return TrackerModels{wifi, hid}.for_part(part);
}

extern "C" int adapter_test_hand_ranges(const CBoneTransform* src) {
    struct Input {
        int ranges = 0;
        vr::EVRInputError UpdateSkeletonComponent(vr::VRInputComponentHandle_t handle,
            vr::EVRSkeletalMotionRange range, const vr::VRBoneTransform_t* bones, uint32_t count) {
            if (handle != 42 || count != 31 || bones[30].position.v[2] != 0.125f ||
                bones[30].orientation.w != 0.8f || bones[30].orientation.y != 0.6f) {
                return vr::VRInputError_InvalidParam;
            }
            ranges |= (1 << range);
            return vr::VRInputError_None;
        }
    } input;
    HandBones bones;
    copy_hand_bones(bones, src);
    return submit_hand_bones(input, 42, bones) ? input.ranges : 0;
}

extern "C" int adapter_test_mixed_hands() {
    static NativeHands hands;
    using Callbacks = SkeletonCallbacks<0, hands>;
    struct Input {
        vr::VRInputComponentHandle_t next = 42;
        vr::VRInputComponentHandle_t last = 0;
        int writes = 0;
        HandBones ranges[2]{};
    } input;
    Callbacks::original_create = [](void* ctx, vr::PropertyContainerHandle_t, const char*,
        const char*, const char*, vr::EVRSkeletalTrackingLevel level,
        const vr::VRBoneTransform_t*, uint32_t, vr::VRInputComponentHandle_t* handle) {
        if (level != vr::VRSkeletalTracking_Estimated) return vr::VRInputError_InvalidParam;
        *handle = static_cast<Input*>(ctx)->next;
        return vr::VRInputError_None;
    };
    Callbacks::original_update = [](void* ctx, vr::VRInputComponentHandle_t handle,
        vr::EVRSkeletalMotionRange range, const vr::VRBoneTransform_t* bones, uint32_t count) {
        if (count != 31) return vr::VRInputError_InvalidParam;
        auto& out = *static_cast<Input*>(ctx);
        ++out.writes;
        out.last = handle;
        std::memcpy(out.ranges[range].data(), bones, sizeof(HandBones));
        return vr::VRInputError_None;
    };
    auto register_left = [&](vr::PropertyContainerHandle_t container) {
        vr::VRInputComponentHandle_t handle = 0;
        return Callbacks::create(&input, container, "/input/skeleton/left", "/skeleton/hand/left",
            "/pose/raw", vr::VRSkeletalTracking_Estimated, nullptr, 0, &handle) ==
            vr::VRInputError_None && handle == input.next;
    };
    HandBones native{};
    for (auto& bone : native) {
        bone.orientation.w = 1.0f;
        bone.position.v[0] = 0.02f;
        bone.position.v[3] = 1.0f;
    }
    std::array<CBoneTransform, 31> measured;
    std::memcpy(measured.data(), native.data(), sizeof(native));
    measured[2].orientation_wxyz[0] = 0.8f;
    measured[2].orientation_wxyz[3] = 0.6f;
    auto send = [&](vr::VRInputComponentHandle_t handle, vr::EVRSkeletalMotionRange range, float x) {
        native[1].position.v[0] = x;
        return Callbacks::update(&input, handle, range, native.data(), 31) == vr::VRInputError_None;
    };
    const auto with = vr::VRSkeletalMotionRange_WithController;
    const auto without = vr::VRSkeletalMotionRange_WithoutController;
    auto mixed = [&](int range) {
        return std::abs(input.ranges[range][2].orientation.z - 0.6f) < 0.0001f;
    };
    hands.start();
    if (!register_left(10) || !send(42, with, 1) || !send(42, without, 2)) return 0;
    hands.route(1, 10, measured.data(), 1);
    hands.route(0, 11, measured.data(), 1);
    if (hands.missing({11, 0}) != 1) return 0;
    hands.route(0, 10, measured.data(), 0x8000);
    if (input.writes != 2 || mixed(0) || mixed(1)) return 0;
    if (!register_left(10)) return 0;
    hands.route(0, 10, measured.data(), 1);
    if (input.writes != 4 || !mixed(0) || !mixed(1) ||
        input.ranges[0][1].position.v[0] != 1 || input.ranges[1][1].position.v[0] != 2) return 0;
    if (!send(42, without, 3) || !mixed(1) || !send(43, with, 4) || mixed(0)) return 0;
    hands.route(0, 0, nullptr, 0);
    if (input.writes != 8 || input.last != 42 || mixed(0) || mixed(1) ||
        input.ranges[0][1].position.v[0] != 1 || input.ranges[1][1].position.v[0] != 3) return 0;
    hands.route(0, 10, measured.data(), 1);
    input.next = 43;
    if (!register_left(10) || mixed(0) || mixed(1)) return 0;
    if (!send(42, with, 5) || mixed(0) || !send(43, with, 6) || !mixed(0)) return 0;
    hands.detach(10);
    if (!register_left(12) || !send(43, with, 7) || mixed(0)) return 0;
    hands.route(0, 12, measured.data(), 1);
    if (!mixed(0)) return 0;
    hands.stop();
    if (mixed(0) || input.ranges[0][1].position.v[0] != 7) return 0;

    struct Host {
        int count = 0;
        const char* serials[2]{};
        bool TrackedDeviceAdded(const char* serial, vr::ETrackedDeviceClass,
                                vr::ITrackedDeviceServerDriver*) {
            if (count < 2) serials[count] = serial;
            ++count;
            return true;
        }
    } host;
    StandaloneHand hand;
    CDriverPose pose{};
    pose.device_is_connected = 1;
    hand.update(host, 0, &pose, measured.data(), 0x7fff);
    hand.update(host, 0, &pose, measured.data(), UINT16_MAX);
    if (host.count != 2 || !std::strcmp(host.serials[0], host.serials[1]) ||
        hand.devices[0]->GetPose().deviceIsConnected ||
        !hand.devices[1]->GetPose().deviceIsConnected) return 0;
    hand.update(host, 0, &pose, measured.data(), 1);
    if (host.count != 2 || !hand.devices[0]->GetPose().deviceIsConnected ||
        hand.devices[1]->GetPose().deviceIsConnected) return 0;
    hand.withdraw();
    return !hand.devices[0]->GetPose().deviceIsConnected;
}

#if defined(_WIN64) || (defined(__linux__) && defined(__x86_64__))
extern "C" int adapter_test_native_hook_lifecycle() {
    return OpenVrProvider::test_native_hook_lifecycle();
}
#endif

extern "C" int adapter_test_feeder_slot_deactivation() {
    return OpenVrProvider::test_feeder_slot_deactivation();
}

extern "C" int adapter_test_virtual_battery_commit_order() {
    struct FakeProps {
        vr::PropertyContainerHandle_t container = vr::k_ulInvalidPropertyContainer;
        vr::ETrackedPropertyError pct_err = vr::TrackedProp_Success;
        int provides_writes = 0;
        int charging_writes = 0;
        int pct_writes = 0;
        bool last_charging = false;
        float last_pct = -1.0f;

        vr::PropertyContainerHandle_t TrackedDeviceToPropertyContainer(vr::TrackedDeviceIndex_t) {
            return container;
        }
        vr::ETrackedPropertyError SetBoolProperty(
            vr::PropertyContainerHandle_t, vr::ETrackedDeviceProperty prop, bool val) {
            if (prop == vr::Prop_DeviceProvidesBatteryStatus_Bool) {
                ++provides_writes;
            } else if (prop == vr::Prop_DeviceIsCharging_Bool) {
                ++charging_writes;
                last_charging = val;
            }
            return vr::TrackedProp_Success;
        }
        vr::ETrackedPropertyError SetFloatProperty(
            vr::PropertyContainerHandle_t, vr::ETrackedDeviceProperty prop, float val) {
            if (prop == vr::Prop_DeviceBatteryPercentage_Float) {
                if (pct_err != vr::TrackedProp_Success) {
                    return pct_err;
                }
                ++pct_writes;
                last_pct = val;
            }
            return vr::TrackedProp_Success;
        }
    } props;

    std::atomic<bool> hint{false};
    VirtualTrackerDevice dev(1, nullptr, "model", &hint);
    dev.set_object_id_for_test(5);

    auto run = [&](float pct, bool charging) {
        const auto plan = dev.plan_battery_update(pct, charging);
        if (!plan.any()) return;
        const auto applied = VirtualTrackerDevice::write_battery_props(&props, plan);
        if (applied.any()) {
            dev.commit_battery_update(applied);
        }
    };

    // 1. Invalid container must not commit cache; next identical update retries all 3 properties.
    props.container = vr::k_ulInvalidPropertyContainer;
    run(0.8f, false);
    if (props.provides_writes != 0 || props.charging_writes != 0 || props.pct_writes != 0) {
        return 1;
    }

    // 2. Partial write failure (pct fails) commits provides+charging and retries pct on next call.
    props.container = 77;
    props.pct_err = vr::TrackedProp_NotYetAvailable;
    run(0.8f, false);
    if (props.provides_writes != 1 || props.charging_writes != 1 || props.pct_writes != 0) {
        return 2;
    }
    props.pct_err = vr::TrackedProp_Success;
    run(0.8f, false);
    if (props.provides_writes != 1 || props.charging_writes != 1 || props.pct_writes != 1 ||
        std::fabs(props.last_pct - 0.8f) > 0.0001f) {
        return 3;
    }

    // 3. Identical values after full commit emit zero writes.
    run(0.8f, false);
    if (props.provides_writes != 1 || props.charging_writes != 1 || props.pct_writes != 1) {
        return 4;
    }

    // 4. Reactivation resets cache and ignores a stale commit from the prior object_id,
    //    so even the exact same (0.5f, true) values still re-emit all 3 properties.
    const auto stale_plan = dev.plan_battery_update(0.5f, true);
    dev.set_object_id_for_test(6);
    dev.commit_battery_update(stale_plan);
    run(0.5f, true);
    if (props.provides_writes != 2 || props.charging_writes != 2 || props.pct_writes != 2) {
        return 5;
    }
    return 0;
}

extern "C" int adapter_test_native_hands_reentrancy_and_drain() {
    // 1. Bounded drain completes immediately for zero and returns false promptly when stuck.
    std::atomic<int32_t> zero_counter{0};
    if (!drain_atomic_counter(zero_counter, 1000000ULL)) return 1;
    std::atomic<int32_t> stuck_counter{1};
    if (drain_atomic_counter(stuck_counter, 2000000ULL)) return 2;

    // 2. NativeHands never holds its mutex across UpdateSkeletonComponent, allowing reentrant
    //    route/detach calls from OpenVR without deadlocking and preserving withdrawal ordering.
    static NativeHands hands;
    using Callbacks = SkeletonCallbacks<1, hands>;
    struct Input {
        int writes = 0;
        bool withdraw_during_submit = false;
        bool detach_during_submit = false;
        vr::PropertyContainerHandle_t detach_target = 10;
        HandBones last_bones{};
    } input;
    Callbacks::original_create = [](void*, vr::PropertyContainerHandle_t, const char*,
        const char*, const char*, vr::EVRSkeletalTrackingLevel,
        const vr::VRBoneTransform_t*, uint32_t, vr::VRInputComponentHandle_t* handle) {
        *handle = 99;
        return vr::VRInputError_None;
    };
    Callbacks::original_update = [](void* ctx, vr::VRInputComponentHandle_t,
        vr::EVRSkeletalMotionRange, const vr::VRBoneTransform_t* bones, uint32_t count) {
        if (count != 31) return vr::VRInputError_InvalidParam;
        auto& out = *static_cast<Input*>(ctx);
        ++out.writes;
        std::memcpy(out.last_bones.data(), bones, sizeof(HandBones));
        if (out.withdraw_during_submit) {
            out.withdraw_during_submit = false;
            // Re-entering NativeHands::route inside submit would deadlock if mutex_ were held.
            hands.route(0, vr::k_ulInvalidPropertyContainer, nullptr, 0);
        }
        if (out.detach_during_submit) {
            out.detach_during_submit = false;
            hands.detach(out.detach_target);
        }
        return vr::VRInputError_None;
    };

    HandBones native{};
    for (auto& bone : native) {
        bone.orientation.w = 1.0f;
        bone.position.v[0] = 0.02f;
        bone.position.v[3] = 1.0f;
    }
    std::array<CBoneTransform, 31> measured{};
    std::memcpy(measured.data(), native.data(), sizeof(native));
    measured[2].orientation_wxyz[0] = 0.8f;
    measured[2].orientation_wxyz[3] = 0.6f;

    hands.start();
    vr::VRInputComponentHandle_t handle = 0;
    if (Callbacks::create(&input, 10, "/input/skeleton/left", "/skeleton/hand/left",
            "/pose/raw", vr::VRSkeletalTracking_Estimated, nullptr, 0, &handle) !=
            vr::VRInputError_None || handle != 99) {
        return 3;
    }

    // Fast path (no active route): reentrant detach during submit must not deadlock.
    input.detach_during_submit = true;
    input.detach_target = 999;
    if (Callbacks::update(&input, 99, vr::VRSkeletalMotionRange_WithoutController,
            native.data(), 31) != vr::VRInputError_None) {
        return 4;
    }

    // Active route: reentrant withdrawal during mixed submit must not deadlock and must
    // leave the native unmixed pose as the final write.
    hands.route(0, 10, measured.data(), 1);
    input.withdraw_during_submit = true;
    if (Callbacks::update(&input, 99, vr::VRSkeletalMotionRange_WithoutController,
            native.data(), 31) != vr::VRInputError_None) {
        return 5;
    }
    if (std::abs(input.last_bones[2].orientation.z) > 0.0001f) {
        return 6;
    }
    if (Callbacks::update(&input, 99, vr::VRSkeletalMotionRange_WithController,
            native.data(), 31) != vr::VRInputError_None) {
        return 7;
    }
    input.withdraw_during_submit = true;
    hands.route(0, 10, measured.data(), 1);
    if (input.withdraw_during_submit || std::abs(input.last_bones[2].orientation.z) > 0.0001f) {
        return 8;
    }
    hands.stop();
    return 0;
}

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
