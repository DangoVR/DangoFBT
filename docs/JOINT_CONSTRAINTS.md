# Joint Constraints Audit & Biomechanical Design

DangoFBT offers two joint constraint modes: `Anatomical` (default) and `Classic`. The table compares the limits in [SlimeVR’s `bodypart-constraints.kt`](https://github.com/SlimeVR/SlimeVR-Server/blob/10c9c5fb/server/core/src/main/java/dev/slimevr/skeleton/bodypart-constraints.kt) with clinical range-of-motion references and explains where the modes differ.

## 1. Clinical Literature References

Normal adult active Range of Motion (ROM) benchmarks used in this audit come from:

1. **AAOS** — American Academy of Orthopaedic Surgeons, *Joint Motion: Method of Measuring and Recording* (standard clinical goniometry reference).
2. **Norkin & White** — C. C. Norkin & D. J. White, *Measurement of Joint Motion: A Guide to Goniometry* (5th ed., F. A. Davis).
3. **Soucie et al. (2011)** — J. M. Soucie et al., *Range of motion measurements: reference values and a database for comparison studies*, Haemophilia 17(3):500–507 (CDC normal joint ROM study).

VR full-body tracking trackers are worn on the body surface or over clothing rather than fixed to bone, so `Anatomical` limits add `+10°` to `+20°` of practical margin above clinical active ROM to accommodate soft-tissue deformation, muscle bulge, clothing/strap shift, mounting angle offsets, and extreme poses (cross-legged sitting, deep squats, lounging) without locking natural motion.

## 2. Coordinate Convention

In `dangofbt-domain`, bone-local frames are right-handed (`+X` right, `+Y` up, `-Z` forward):

- **Ankle (`LowerLeg → Foot`)**:
  - `+X`: dorsiflexion (toes up); `-X`: plantarflexion (toes down)
  - `±Y`: horizontal yaw (toe-in / toe-out)
  - `Z`: inversion/eversion — right-handed `+Z` rotates sole normal `(0, -1, 0)` toward `+X`, so for `LeftFoot` (`-X` side) `+Z` is inversion (sole tilts inward, needed when sitting cross-legged or in a side lunge) and `-Z` is eversion; for `RightFoot` (`+X` side) `-Z` is inversion and `+Z` is eversion.
- **Knee (`UpperLeg → LowerLeg`)**:
  - `-X`: knee flexion; `+X`: hyperextension
  - `±Y`: tibial axial rotation (around the shin's own long axis)
  - `±Z`: varus/valgus sideways bending
- **Elbow / Forearm (`UpperArm → LowerArm`)**:
  - Anterior-medial horizontal humeral hinge sector `[+X .. +side * Z]` (`+X` forward flexion under palms-to-thighs Standing Full Reset through `45°` neutral hang to `+side * Z` = `-(-side * Z)` medial flexion under palms-back / T-pose mounts)
  - `±Y`: forearm pronation/supination (around the forearm's own long axis)
  - `-side * Z` / `-X`: outward lateral valgus break and backward hyperextension

## 3. Joint-by-Joint Audit Table

| Joint (Parent → Child) | Upstream (`Classic`) | Clinical Normal ROM (AAOS / Norkin & White) | Audit Findings | DangoFBT `Anatomical` Limit |
|---|---|---|---|---|
| **Ankle** (`LowerLeg → Foot`) | `hinge(X, -45°..+20°, dev=55°)` | Plantarflexion `50°`, Dorsiflexion `20°` (weight-bearing squat/kneel with `floor_clip` `45°–108°`), Inversion `35°`, Eversion `15°`, **Horizontal Yaw `±10°–15°`** | Isotropic `55°` cone bundles Y-yaw with Z-roll, allowing `55°` horizontal foot twisting; plantarflexion `-45°` and dorsiflexion `+20°` are tight for squats, side lunges, and floor kneeling, while `to_euler_yxz` gimbal-flips past `±90°` and world-`+Y` heading projection flips hemisphere sign during external leg rotation or supine butterfly poses. | Intrinsic shin-local (`parent⁻¹ * child`) C1-smooth quaternion decomposition (`X ∈ [-60°, +110°]`, asymmetric `Z` `55°` inversion / `30°` eversion widening smoothly to `50°` roll and `42°` twist across `+35°..+85°` squat/kneel dorsiflexion so flat feet never tiptoe, `Y ≤ ±25°`, smoothstep-blended into shin-yaw-decoupled `Y ∈ [-25°, +25°]` + residual `Y ≤ 15°` in forward-facing plantarflexion); `Classic` dorsiflexion raised to `+110°`. |
| **Knee** (`UpperLeg → LowerLeg`) | `hinge(X, -165°..+6°, dev=65°)` | Flexion `135°` (deep squat `150°–160°`), Hyperext `0°–5°`, **Varus/Valgus `~0°–5°`**, **Tibial Yaw**: `~0°` straight → `30°–45°` at `90°` flexion | `65°` cone allows extreme sideways knee bending and straight-leg twisting; compounds with ankle drift when sitting cross-legged. | Hinge-first (`twist_about(X)` `∈ [-165°, +10°]`) + residual `swing_twist_y`: sideways `Z ≤ ±22°`, tibial `Y` ramps smoothly from `±20°` (straight) to `±45°` (`≥ 90°` flexion). |
| **Hip** (`Hip → UpperLeg`) | `hinge(X, -50°..+165°, dev=90°)` | Flexion `120°–135°`, Extension `30°`, Abduction `45°` (splits `70°–85°`), Adduction `20°–30°`, Int/Ext Rot `±45°` | Loose but necessary for cross-legged sitting / splits in VR. | Retained (`hinge(X, -50°..+165°, dev=90°)`). |
| **Neck** (`Neck → UpperChest`) | `swing_twist(twist=95°, swing=105°)` | Cervical Rot `60°–80°`, Flex/Ext/Lat `45°` | `105°` swing far exceeds cervical ROM (`45°–60°`). | `swing_twist(twist=90°, swing=85°)` when `Neck` is tracked; constrains physical `UpperChest` against `Head` (`Classic` `95°/105°`) when `Neck` is untracked so deep look-down does not drag the chest forward. |
| **Mid-Spine** (`LowerChest`, `UpperWaist`, `LowerWaist`) | `30/40`, `35/60`, `35/55` | Thoracolumbar total: Rot `30°–45°`, Flex `60°`, Ext `25°`, Lat `25°` | Imputed segments are not constrained unless physical trackers are assigned; kept with margin for multi-tracker spine setups. | Retained. |
| **Hip Root** (`LowerWaist → Hip`) | `swing_twist(twist=50°, swing=80°)` | Part of thoracolumbar total (`30°–45°` rot, `60°` flex) | Single-segment `50°` twist / `80°` swing is overly permissive even for 2-tracker chest+hip setups. | `swing_twist(twist=45°, swing=70°)`. |
| **Shoulder** (`Neck → Shoulder`) | `swing_twist(twist=105°, swing=70°)` | Scapular elevation/protraction `~20°–30°` | `105°` twist allows clavicle inversion when shoulder trackers are worn. | `swing_twist(twist=60°, swing=55°)`. |
| **Upper Arm** (`Shoulder → UpperArm`) | `hinge(±Y, -40°..+125°, dev=180°)` | Flexion/Abduction `180°`, Int Rot `70°`, Ext Rot `90°` | Ball-and-socket 3D swing is physiologically `~180°`. | Retained. |
| **Elbow / Forearm** (`UpperArm → LowerArm`) | `hinge(∓Z, -160°..0°, dev=90°)` | Flexion `150°`, Extension `0°`, **Sideways `~0°–5°`**, **Pronation/Supination `±80°`** | The `90°` cone accommodates natural pronation and supination but also allows `90°` of sideways bending. The fixed `∓Z` hinge limits `+X` forward flexion after a palms-to-thighs Standing Full Reset. | Flexion `0°..165°` from forward (`+X`) to medial (`+side * Z`). Up to `45°` of swing, carry cannot exceed the larger positive flexion component or `22°`. The limit is `0°` at full extension and blends back to `22°` between `45°` and `90°` of swing. Forearm twist remains `±95°`. |
| **Wrist** (`LowerArm → Hand`) | `swing_twist(twist=70°, swing=95°)` | Flexion `80°`, Extension `70°`, Radial/Ulnar `20°–30°` | Reasonable engineering compromise for wrist trackers. | Retained. |
| **Fingers (Intermediate / Distal)** | `hinge(±Z, -5°..+110°, 3.0)` **(Bug: 3.0 rad = 171.9°)** | PIP/DIP Flexion `90°–110°`, Extension `0°–5°`, Sideways `~0°–3°` | **Confirmed upstream bug** (`bodypart-constraints.kt:30` omitted `* FastMath.DEG_TO_RAD`). | Fixed to `3.0°` (`rad(3.0)`) in **both** `Anatomical` and `Classic` modes. |
| **Toes** (`Foot → Toes`) | `hinge(-X, -70°..+90°, dev=30°)` | Extension `70°–90°`, Flexion `30°–45°` | Slightly loose, minimal practical impact. | Retained. |

With a tracked upper arm and no forearm tracker, the solver uses the hand rotation to estimate forearm orientation. Anatomical mode applies the same elbow limits to this estimate as to a tracked forearm. Classic mode and disabled limits leave the estimate unchanged. The controller position does not move the tracked elbow.

## 4. Knee and foot contact

With joint limits enabled, both modes constrain the measured foot rotation relative to the shin before leg IK. Skating correction or floor contact can then change the shin angle.

- **Classic** keeps the foot rotation from the input pass, even if IK moves the shin.
- **Anatomical** checks the original measurement against the updated shin after leg IK and again if floor clipping requires a second solve. This limits ankle twist when sitting cross-legged.

With joint limits disabled, neither mode clamps the measured foot rotation. The leg IK solver still uses its Classic limits. Foot planting and toe snapping apply only to feet without active rotation tracking.

Near full extension, a small change in ankle height can cause a much larger change in knee position. The solver keeps the tracked sideways bend and limits how far the knee moves forward as the hip-to-ankle distance shortens. Both floor corrections use the same starting pose. A knee that starts bent backward can briefly leave the sole just below the floor as it straightens.

When you sit on your heels or cross your legs, the floor constrains the height of a tracked knee and foot. As the leg folds, the foot lock releases so the shin can pivot around the knee. A measured ankle position still takes priority. The solver also reduces how much shin twist it applies to the thigh.

When both knees would sink below the floor in a deep kneel, the solver lifts them together. It keeps the pelvis at the height set by the headset and torso. If the foot cannot clear the floor within the knee limit, the knee stays supported even if part of the foot dips below the floor.

Both modes normally limit knee flexion to 165°. If the knee rests on the floor and the foot would still penetrate it, the floor correction can add up to 7° of flexion. This requires rotation tracking on both the thigh and shin. The allowance fades as the knee leaves the floor.

### Kneeling on a bed

With floor clipping on, kneel upright on both knees for a moment before sitting back. DangoFBT estimates the surface height from your knees while they are steady. It needs a calibrated floor, a headset that tracks position and rotation trackers on both thighs and shins.

As you sit back, the solver allows about 2 cm of compression before supporting your knees. Your ankles can move freely and your headset and torso still determine hip height. This support ends when you leave the kneeling pose. It never changes the room floor.

### Yaw reset with extended legs

When seated, look straight ahead and extend your legs in front of you. With a tracked upright torso and a positional headset, yaw reset aligns the long axes of the thighs and shins. Twisting a shin no longer changes the direction used to align it. The ankle still follows the configured foot shift.

When seated this way or lying on your back, yaw reset also treats a slight outward foot turn as toes pointing up. You can still turn your feet after the reset. Standing up clears this temporary reference without changing the saved mounting.

### Lying down

As the tracked torso approaches horizontal, the solver fades out extra knee spacing and reduces the influence of thigh rotations on the spine. A pillow can tilt the headset without changing this decision. The standing and bent lower-leg alignment settings still apply.

With joint limits on, a nearly straight, horizontal leg can show a sideways kink when the thigh and shin disagree. The solver leaves the first 6° alone and shares the correction between the two segments, up to 3° each. It does not pull the legs together. The correction fades as you raise, bend or cross a leg, or roll onto your side. A measured knee or ankle position takes priority.

With continuous calibration on, the solver also checks for a persistent difference between chest and hip headings while you lie still on your back or stomach. It needs a tracked chest and hip and a steady headset reference. After four quiet seconds, the chest turns toward the hip at up to 0.2° per second. The first 5° of difference are left alone. The correction covers at most half the excess, up to 5°, and tapers off for large turns. Moving or sitting up releases it. A sustained sideways bend can look like drift, so the solver never forces the two headings to match.

## 5. Gimbal-Lock-Free Decompositions

- **Ankle**: operates strictly in the intrinsic shin-local frame (`local = parent⁻¹ * child`) using Euler-free `twist_about(X)` / `twist_about(Z)` quaternion factorization (`X ∈ [-60°, +110°]`, asymmetric `Z` widening smoothly across `+35°..+85°` dorsiflexion to accommodate knee-flexed tibial twist on flat feet, `Y ≤ ±25°`), smoothstep-blended into shin-axis yaw decoupling (`l_zx.atan2(l_zz) ∈ [-25°, +25°]`) during forward-facing plantarflexion (`l_zy > 0 && l_zz > 0.15`) — completely free of `±90°` `YXZ` gimbal lock and world-`+Y` projection sign flips across external leg rotation and supine poses.
- **Knee & Elbow**: flexion passes through `90°` and approaches `165°` when kneeling or folding arms. Knee extracts primary sagittal hinge flexion (`twist_about(X)`) *first* and decomposes residual varus/twist via `swing_twist_y()` on `flex⁻¹ * local`, while Elbow projects pronation-invariant great-circle flexion (`[0°, 165°]`) across the `[+X .. +side * Z]` anterior-medial humeral hinge sector *first* and extracts residual carrying swing (`from_two_vectors(-Y, rem * -Y)`) plus holonomy-regularized `+Y` pronation (`carry⁻¹ * rem` within `≤ 24°` carry blending to `full_swing⁻¹ * local` by `72°`) — avoiding both `±90°` Euler gimbal lock and `swing_twist_y()`'s `180°`-swing `1 / cos(flex / 2)` singularity across the full `0°..165°` flexion range.
