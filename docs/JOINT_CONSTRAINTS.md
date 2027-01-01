# Joint constraints audit and biomechanical design

DangoFBT offers two joint constraint modes: `Anatomical` (default) and `Classic`. The table compares the limits in [SlimeVR's `bodypart-constraints.kt`](https://github.com/SlimeVR/SlimeVR-Server/blob/10c9c5fb/server/core/src/main/java/dev/slimevr/skeleton/bodypart-constraints.kt) with clinical range-of-motion references and explains where the modes differ.

## 1. Clinical literature references

Normal adult active Range of Motion (ROM) benchmarks in this audit come from three clinical sources:

1. **AAOS.** American Academy of Orthopaedic Surgeons, *Joint Motion: Method of Measuring and Recording* (standard clinical goniometry reference).
2. **Norkin and White.** C. C. Norkin and D. J. White, *Measurement of Joint Motion: A Guide to Goniometry* (5th ed., F. A. Davis).
3. **Soucie et al. (2011).** J. M. Soucie et al., *Range of motion measurements: reference values and a database for comparison studies*, Haemophilia 17(3):500-507 (CDC normal joint ROM study).

VR full-body trackers sit on skin or clothing rather than bone. `Anatomical` limits add `+10°` to `+20°` of margin above clinical active ROM to accommodate soft-tissue deformation, muscle bulge, strap shift, mounting offsets, and deep poses (cross-legged sitting, deep squats, lounging) without locking natural motion.

## 2. Coordinate convention

In `dangofbt-domain`, bone-local frames are right-handed (`+X` right, `+Y` up, `-Z` forward):

- **Ankle (`LowerLeg → Foot`)**:
  - `+X` is dorsiflexion (toes up); `-X` is plantarflexion (toes down).
  - `±Y` is horizontal yaw (toe-in and toe-out).
  - `Z` is inversion and eversion. Right-handed `+Z` rotates the sole normal `(0, -1, 0)` toward `+X`. On `LeftFoot` (`-X` side), `+Z` is inversion (sole tilts inward during cross-legged sitting or a side lunge) and `-Z` is eversion. On `RightFoot` (`+X` side), `-Z` is inversion and `+Z` is eversion.
- **Knee (`UpperLeg → LowerLeg`)**:
  - `-X` is knee flexion; `+X` is hyperextension.
  - `±Y` is tibial axial rotation around the shin's long axis.
  - `±Z` is varus and valgus sideways bending.
- **Elbow and forearm (`UpperArm → LowerArm`)**:
  - Anterior-medial horizontal humeral hinge sector `[+X .. +side * Z]` spans `+X` forward flexion (palms-to-thighs Standing Full Reset) through `45°` neutral hang to `+side * Z` medial flexion (palms-back or T-pose mounts).
  - `±Y` is forearm pronation and supination around the forearm's long axis.
  - `-side * Z` and `-X` represent outward lateral valgus break and backward hyperextension.

## 3. Joint-by-joint audit table

| Joint (Parent → Child) | Upstream (`Classic`) | Clinical normal ROM (AAOS, Norkin and White) | Audit findings | DangoFBT `Anatomical` limit |
|---|---|---|---|---|
| **Ankle** (`LowerLeg → Foot`) | `hinge(X, -45°..+20°, dev=55°)` | Plantarflexion `50°`, dorsiflexion `20°` (weight-bearing squat or kneel with `floor_clip`: `45°` to `108°`), inversion `35°`, eversion `15°`, horizontal yaw `±10°` to `±15°`. | An isotropic `55°` cone bundles Y-yaw with Z-roll, allowing `55°` horizontal foot twisting. Plantarflexion `-45°` and dorsiflexion `+20°` are tight for squats, side lunges, and floor kneeling. `to_euler_yxz` gimbal-flips past `±90°`, and world-`+Y` heading projection flips hemisphere sign during external leg rotation or supine butterfly poses. | Intrinsic shin-local (`parent⁻¹ * child`) C1-smooth quaternion decomposition. `X` stays in `[-60°, +110°]`. Asymmetric `Z` allows `55°` inversion and `30°` eversion, widening to `50°` roll and `42°` twist across `+35°` to `+85°` squat or kneel dorsiflexion so flat feet do not tiptoe. `Y` stays within `±25°` and blends smoothly into shin-yaw-decoupled `Y ∈ [-25°, +25°]` plus residual `Y ≤ 15°` during forward-facing plantarflexion. `Classic` dorsiflexion is raised to `+110°`. |
| **Knee** (`UpperLeg → LowerLeg`) | `hinge(X, -165°..+6°, dev=65°)` | Flexion `135°` (deep squat `150°` to `160°`), hyperextension `0°` to `5°`, varus and valgus `~0°` to `5°`, tibial yaw `~0°` straight to `30°` to `45°` at `90°` flexion. | A `65°` cone allows extreme sideways knee bending and straight-leg twisting, which compounds with ankle drift when sitting cross-legged. | Hinge-first (`twist_about(X)` in `[-165°, +10°]`) plus residual `swing_twist_y`. Sideways varus `Z` stays within `±22°` up to `90°` flexion, and tibial yaw `Y` ramps smoothly from `±20°` (straight) to `±45°` at `90°` flexion. Across `90°` to `140°` deep flexion, a smooth ramp widens varus `Z` from `±22°` to `±36°` and tibial yaw `Y` from `±45°` to `±60°` to absorb cross-legged thigh-strap skin twist. |
| **Hip** (`Hip → UpperLeg`) | `hinge(X, -50°..+165°, dev=90°)` | Flexion `120°` to `135°`, extension `30°`, abduction `45°` (splits `70°` to `85°`), adduction `20°` to `30°`, internal and external rotation `±45°`. | Loose, but needed for cross-legged sitting and splits in VR. | Retained (`hinge(X, -50°..+165°, dev=90°)`). |
| **Neck** (`Neck → UpperChest`) | `swing_twist(twist=95°, swing=105°)` | Cervical rotation `60°` to `80°`; flexion, extension, and lateral bend `45°`. | `105°` swing far exceeds cervical ROM (`45°` to `60°`). | `swing_twist(twist=90°, swing=85°)` when `Neck` is tracked. When `Neck` is untracked, constrains physical `UpperChest` against `Head` (`Classic` `95°` twist and `105°` swing) so deep look-down does not drag the chest forward. |
| **Mid-spine** (`LowerChest`, `UpperWaist`, `LowerWaist`) | `30/40`, `35/60`, `35/55` | Thoracolumbar total: rotation `30°` to `45°`, flexion `60°`, extension `25°`, lateral bend `25°`. | Imputed segments are not constrained unless physical trackers are assigned; margins support multi-tracker spine setups. | Retained. |
| **Hip root** (`LowerWaist → Hip`) | `swing_twist(twist=50°, swing=80°)` | Part of thoracolumbar total (`30°` to `45°` rotation, `60°` flexion). | Single-segment `50°` twist and `80°` swing are overly permissive even for 2-tracker chest and hip setups. | `swing_twist(twist=45°, swing=70°)`. |
| **Shoulder** (`UpperChest → Shoulder`; upstream `Neck → Shoulder`) | `swing_twist(twist=105°, swing=70°)` | Scapular elevation and protraction `~20°` to `30°`. | `105°` twist allows clavicle inversion when shoulder trackers are worn, and constraining against `Neck` lets head turns drag active shoulder trackers. | Constrains shoulders against `UpperChest` (`UpperChest → Shoulder`) while keeping topological attachment at `Neck.tail`. `Anatomical` uses `swing_twist(twist=60°, swing=55°)`. |
| **Upper arm** (`Shoulder → UpperArm`) | `hinge(±Y, -40°..+125°, dev=180°)` | Flexion and abduction `180°`, internal rotation `70°`, external rotation `90°`. | Ball-and-socket 3D swing is physiologically `~180°`. | Retained. |
| **Elbow and forearm** (`UpperArm → LowerArm`) | `hinge(∓Z, -160°..0°, dev=90°)` | Flexion `150°`, extension `0°`, sideways `~0°` to `5°`, pronation and supination `±80°`. | The `90°` cone allows natural pronation and supination, but also allows `90°` of sideways bending. The fixed `∓Z` hinge limits `+X` forward flexion after a palms-to-thighs Standing Full Reset. | Flexion `0°` to `165°` from forward (`+X`) to medial (`+side * Z`). Up to `45°` of swing, carry cannot exceed the larger positive flexion component or `22°`. The limit is `0°` at full extension and blends back to `22°` between `45°` and `90°` of swing. Forearm twist remains `±95°`. |
| **Wrist** (`LowerArm → Hand`) | `swing_twist(twist=70°, swing=95°)` | Flexion `80°`, extension `70°`, radial and ulnar deviation `20°` to `30°`. | Reasonable engineering compromise for wrist trackers. | Retained. |
| **Fingers (`ThumbProximal`, `ThumbDistal`, Intermediate, Distal)** | `hinge(±Z, -5°..+110°, 3.0)` (bug: `3.0 rad = 171.9°`) | PIP and DIP flexion `90°` to `110°`, extension `0°` to `5°`, sideways `~0°` to `3°`. | Confirmed upstream bug (`bodypart-constraints.kt:30` omitted `* FastMath.DEG_TO_RAD`). | Fixed to `3.0°` (`rad(3.0)`) sideways limit in both `Anatomical` and `Classic` modes. Uses `hinge(-X, -5°..+100°, 3.0°)` for `ThumbProximal` and `ThumbDistal`, alongside `hinge(±Z, -5°..+110°, 3.0°)` for long-finger intermediate and distal segments. |
| **Toes** (`Foot → Toes`) | `hinge(-X, -70°..+90°, dev=30°)` | Extension `70°` to `90°`, flexion `30°` to `45°`. | Slightly loose, with minimal practical impact. | Retained. |

With a tracked upper arm and no forearm tracker, the solver uses the hand rotation to estimate forearm orientation. Anatomical mode applies the same elbow limits to this estimate as to a tracked forearm. Classic mode and disabled limits leave the estimate unchanged. The controller position does not move the tracked elbow.

## 4. Knee and foot contact

With joint limits enabled, both modes constrain the measured foot rotation relative to the shin before leg IK. Skating correction or floor contact can then change the shin angle.

- **Classic** keeps the foot rotation from the input pass, even if IK moves the shin.
- **Anatomical** checks the original measurement against the updated shin after leg IK and again if floor clipping requires a second solve. This limits ankle twist when sitting cross-legged. When the foot and shin orientations differ by 120° to 145°, the solver gradually reduces the foot tracker's influence. Beyond 145° the foot follows the shin. This prevents a jump between opposite flexion limits at −155°. If a foot stops following its tracker after assignment, check the mounting direction and do a full reset.

With joint limits disabled, neither mode clamps the measured foot rotation. The leg IK solver still uses its Classic limits. Foot planting and toe snapping apply only to feet without active rotation tracking.

Near full extension, a small change in ankle height can cause a much larger change in knee position. The solver keeps the tracked sideways bend and limits how far the knee moves forward as the hip-to-ankle distance shortens. Both floor corrections use the same starting pose. A knee that starts bent backward can briefly leave the sole just below the floor as it straightens.

When you sit on your heels or cross your legs, the floor constrains the height of a tracked knee and foot. As the leg folds, the foot lock releases so the shin can pivot around the knee. A measured ankle position still takes priority. The solver also reduces how much shin twist it applies to the thigh.

When both knees would sink below the floor in a deep kneel, the solver lifts them together. It keeps the pelvis at the height set by the headset and torso. If the foot cannot clear the floor within the knee limit, the knee stays supported even if part of the foot dips below the floor.

Both modes normally limit knee flexion to 165°. If the knee rests on the floor and the foot would still penetrate it, the floor correction can add up to 7° of flexion. This requires rotation tracking on both the thigh and shin. The allowance fades as the knee leaves the floor.

### Knee and foot contact with game proportions

When narrower avatar hips would push the knees together, the game pose solver tries to preserve up to 4 cm of the physical knee gap. The correction fades as you cross your knees. Near full extension, small ankle adjustments preserve the measured bend direction so the knee does not flip.

When you lie on your side, the solver also checks the space between the thighs and between the calves. If the game proportions bring them too close, it restores lost knee spacing without widening the avatar's hips. Crossed ankles can stay crossed. This extra adjustment fades as you put weight on your feet or knees or roll out of the side-lying pose.

Game output smooths changes in knee and foot support during weight shifts and landings. Foot support releases faster once the ankle and toes have both risen more than 1 cm above their loaded positions. Lifting just the heel keeps the normal smoothing.

### Kneeling on a bed

With floor clipping on, kneel upright on both knees for a moment before sitting back. DangoFBT estimates the surface height from your knees while they are steady. It needs a calibrated floor, a headset that tracks position and rotation trackers on both thighs and shins.

As you sit back, the solver allows about 2 cm of compression before supporting your knees. Your ankles can move freely and your headset and torso still determine hip height. This support ends when you leave the kneeling pose. It never changes the room floor.

### Yaw reset with extended legs

When seated, look straight ahead and extend your legs in front of you. With a tracked upright torso and a positional headset, yaw reset aligns the long axes of the thighs and shins. Twisting a shin no longer changes the direction used to align it. The ankle still follows the configured foot shift.

When seated this way or lying on your back, yaw reset also treats a slight outward foot turn as toes pointing up. You can still turn your feet after the reset. Standing up clears this temporary reference without changing the saved mounting.

### Conflicting head and leg measurements

If both ankles would fall more than 25 cm below the floor, lifting them straight up can bring them through the hips and flip the knees. When a head position is available and neither leg has a measured position, the solver allows the feet to move forward along the floor and guides the knees upward. It keeps the measured head position. If the head and chest point nearly opposite ways, the solver reduces the influence of the head on the tracked chest and inferred neck to avoid a sudden turn at 180°.

### Sitting up with both legs extended

With anatomical joint limits on, the solver uses the tracked upper chest and hips to estimate the curve between them as you sit up. It needs a positional headset and rotations from the upper chest, hips, thighs and shins. Tracking an intermediate spine segment takes priority over this estimate.

Once both thighs are within 10° of horizontal or higher, raising a knee or letting your shins hang over the edge of a bed no longer changes how the solver estimates your spine. The estimate fades as you stand up or tuck your shins behind you to kneel.

When both legs point forward and rise together, the solver lowers their shared angle by up to 4°. Each thigh and shin turn together, so this adjustment preserves knee flexion. The solver also eases sideways knee bends beyond 6°. These corrections fade as you lift or bend a leg. A tracked hip, knee or ankle position takes priority. Motion capture mode bypasses both corrections.

When you pull a leg back, the correction fades gradually so the other ankle does not snap up. This smoothing applies to the correction, not the measured motion. The shared angle changes by at most 18° per second. Small, simultaneous leg lifts can look like tracker tilt. The solver does not assume a bed height or lock the feet in place.

### Lying down

As the tracked torso approaches horizontal, the solver fades out extra knee spacing and reduces the influence of thigh rotations on the spine. A pillow can tilt the headset without changing this decision. The standing and bent lower-leg alignment settings still apply.

When you lie on your back or stomach, the chest and pelvis determine how much sideways hip tilt to correct. The thighs help distinguish tracker misalignment from a real sideways bend. Raising one leg leaves the other as the heading reference. When both knees point up, the solver uses the axes around which the thighs bend.

When you lie face down with your legs extended, floor clipping lifts the leg from the hip so the toes can clear the floor without bending the knee. **Foot Shift** still places the ankle relative to the shin. With a nonzero shift, the line from knee to ankle can look angled even when the thigh and shin trackers agree.

With joint limits on, a nearly straight, horizontal leg can show a sideways kink when the thigh and shin disagree. The solver leaves the first 6° alone and shares the correction between the two segments, up to 3° each. It does not pull the legs together. The correction fades as you raise, bend or cross a leg, or roll onto your side. A measured knee or ankle position takes priority.

With continuous calibration on, the solver also checks for a persistent difference between chest and hip headings while you lie still on your back or stomach. It needs a tracked chest and hip and a steady headset reference. After four quiet seconds, the chest turns toward the hip at up to 0.2° per second. The first 5° of difference are left alone. The correction covers at most half the excess, up to 5°, and tapers off for large turns. Moving or sitting up releases it. A sustained sideways bend can look like drift, so the solver never forces the two headings to match.

## 5. Gimbal-lock-free decompositions

- **Ankle.** Operates strictly in the intrinsic shin-local frame (`local = parent⁻¹ * child`) using Euler-free `twist_about(X)` and `twist_about(Z)` quaternion factorization (`X ∈ [-60°, +110°]`, `Y ≤ ±25°`). Asymmetric `Z` widens smoothly across `+35°` to `+85°` dorsiflexion to accommodate knee-flexed tibial twist on flat feet. During forward-facing plantarflexion (`l_zy > 0 && l_zz > 0.15`), a smoothstep blend decouples shin-axis yaw (`l_zx.atan2(l_zz) ∈ [-25°, +25°]`). This avoids `±90°` `YXZ` gimbal lock and world-`+Y` projection sign flips during external leg rotation and supine poses.
- **Knee and elbow.** Flexion passes through `90°` and approaches `165°` when kneeling or folding arms. Knee extracts primary sagittal hinge flexion (`twist_about(X)`) first, then decomposes residual varus and twist via `swing_twist_y()` on `flex⁻¹ * local`. Elbow projects pronation-invariant great-circle flexion (`[0°, 165°]`) across the `[+X .. +side * Z]` anterior-medial humeral hinge sector first, then extracts residual carrying swing (`from_two_vectors(-Y, rem * -Y)`) and holonomy-regularized `+Y` pronation (`carry⁻¹ * rem` within `≤ 24°` carry, blending to `full_swing⁻¹ * local` by `72°`). Both avoid `±90°` Euler gimbal lock and the `swing_twist_y()` `180°`-swing `1 / cos(flex / 2)` singularity across the full `0°` to `165°` flexion range.
