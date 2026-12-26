#pragma once

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct DangoFbtDriverRuntime DangoFbtDriverRuntime;

typedef struct CDriverPose {
    double pos[3];
    double rot_wxyz[4];
    double vel[3];
    double ang_vel[3];
    double world_from_driver_pos[3];
    double world_from_driver_rot_wxyz[4];
    double pose_time_offset;
    int32_t tracking_result;
    uint8_t pose_is_valid;
    uint8_t device_is_connected;
    uint8_t will_drift_in_yaw;
    uint8_t should_apply_head_model;
} CDriverPose;

typedef struct CBoneTransform {
    float position[4];
    float orientation_wxyz[4];
} CBoneTransform;

typedef struct CFeederPoseSample {
    uint32_t device_index;
    int32_t device_class;
    int32_t tracking_result;
    uint8_t device_is_connected;
    uint8_t pose_is_valid;
    uint8_t has_battery;
    uint8_t is_charging;
    float battery_percentage;
    float matrix_3x4[12];
    float velocity[3];
    float angular_velocity[3];
    uint64_t retrieved_at_ns;
    uint64_t reference_generation;
} CFeederPoseSample;

typedef struct CFeederDeviceMeta {
    uint32_t device_index;
    int32_t device_class;
    int32_t controller_role_hint;
    const char* tracking_system;
    const char* serial;
    const char* model;
    const char* manufacturer;
    const char* controller_type;
    const char* render_model_path;
} CFeederDeviceMeta;

typedef struct CFullDriverPose {
    double pose_time_offset;
    double world_from_driver_rot_wxyz[4];
    double world_from_driver_pos[3];
    double driver_from_head_rot_wxyz[4];
    double driver_from_head_pos[3];
    double pos[3];
    double vel[3];
    double acc[3];
    double rot_wxyz[4];
    double ang_vel[3];
    double ang_acc[3];
    int32_t tracking_result;
    uint8_t pose_is_valid;
    uint8_t will_drift_in_yaw;
    uint8_t should_apply_head_model;
    uint8_t device_is_connected;
    uint8_t is_deactivation_synthetic;
} CFullDriverPose;

typedef struct CControllerCandidate {
    uint8_t side;
    uint8_t connected;
    uint32_t device_index;
    const char* serial;
} CControllerCandidate;

typedef struct CHostCallbacks {
    void* ctx;
    void (*log_fn)(void* ctx, uint8_t level, const char* msg);
    uint8_t (*add_virtual_tracker)(
        void* ctx,
        uint8_t body_part,
        const char* serial,
        const char* tracker_role);
    void (*update_virtual_pose)(void* ctx, uint8_t body_part, const CDriverPose* pose);
    // A null pose withdraws the hand. UINT32_MAX selects a standalone virtual hand.
    void (*update_skeletal_hand)(
        void* ctx, uint8_t side, const CDriverPose* pose, const CBoneTransform* bones,
        uint16_t coverage, uint32_t controller_index);
    void (*update_virtual_battery)(void* ctx, uint8_t body_part, float battery_pct, uint8_t charging);
    void (*update_tracker_models)(void* ctx, uint64_t wifi, uint64_t hid);
    uint32_t (*get_raw_poses)(
        void* ctx,
        CFeederPoseSample* out_poses,
        uint32_t max_count,
        uint64_t* out_universe_id,
        uint8_t* out_has_universe);
    uint8_t (*get_device_meta)(
        void* ctx,
        uint32_t device_index,
        void (*cb)(void* user_data, const CFeederDeviceMeta* meta),
        void* user_data);
    void (*get_chaperone_sources)(
        void* ctx,
        void (*cb)(void* user_data, const char* driver_json, const char* driver_path),
        void* user_data);
    void (*submit_controller_pose)(void* ctx, uint32_t device_index, const CFullDriverPose* pose);
    uint8_t (*sync_fallback_hook)(
        void* ctx,
        uint8_t arm_hook,
        int32_t left_device_index,
        int32_t right_device_index,
        uint8_t suppress_left,
        uint8_t suppress_right,
        uint8_t intercept_loss_left,
        uint8_t intercept_loss_right);
    void (*get_controller_candidates)(
        void* ctx,
        void (*cb)(void* user_data, const CControllerCandidate* candidates, uint32_t count),
        void* user_data);
    uint8_t (*sync_native_hands)(
        void* ctx, uint8_t configured, uint32_t left_index, uint32_t right_index);
} CHostCallbacks;

DangoFbtDriverRuntime* dangofbt_driver_init(const CHostCallbacks* callbacks);
void dangofbt_driver_cleanup(DangoFbtDriverRuntime* runtime);
void dangofbt_driver_run_frame(DangoFbtDriverRuntime* runtime, uint8_t hmd_ready);
void dangofbt_driver_on_device_activated(DangoFbtDriverRuntime* runtime, uint8_t body_part);
void dangofbt_driver_on_device_deactivated(DangoFbtDriverRuntime* runtime, uint8_t body_part);
void dangofbt_driver_get_pose(DangoFbtDriverRuntime* runtime, uint8_t body_part, CDriverPose* out_pose);
void dangofbt_driver_hook_native_pose(
    DangoFbtDriverRuntime* runtime,
    uint32_t device_index,
    const CFullDriverPose* pose);

// Three distinct 31-bone arrays. Zero leaves the controller's original input in effect.
uint8_t dangofbt_driver_mix_hand(
    uint16_t coverage, const CBoneTransform* measured,
    const CBoneTransform* native_bones, CBoneTransform* out_bones);

void* adapter_hmd_driver_factory(const char* interface_name, int* return_code);

#ifdef __cplusplus
}
#endif
