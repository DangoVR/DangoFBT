# Bundled SteamVR integration

Start DangoFBT before or after SteamVR. On Windows and Linux, controller shortcuts connect when SteamVR starts and reconnect when it restarts. DangoFBT stays open when SteamVR exits unless you enable **Close with SteamVR** under **Settings → Behaviour → Desktop**. VRChat OSC, VMC, and BVH work without SteamVR.

On Windows, the dashboard, calibration guide, and controller shortcuts wait for SteamVR's compositor and connect one at a time. Tracking can start before these features are ready.

If **Settings → Logs** shows "Access is denied" for `vrserver`, run Steam, SteamVR, and DangoFBT under the same Windows account without **Run as administrator**. Exit DangoFBT and restart SteamVR before opening your game again. Restarting the game alone can leave it waiting for the same SteamVR session.

## Bind controller buttons

With SteamVR and DangoFBT running, open **SteamVR Settings → Controllers → Manage Controller Bindings**. Select **DangoFBT** with the three-color dango logo.

Choose a controller and edit its bindings. You can assign yaw reset, full reset, mounting calibration, feet-only mounting calibration, or pause and resume tracking. Action names follow SteamVR's language independently of the desktop language. Existing bindings keep working under the same application key.

If DangoFBT is missing, open **Settings → Add-on Maintenance → SteamVR controller shortcuts** in DangoFBT. Turn on **Enable automatically with SteamVR**, or expand **Advanced diagnostics** to check the status and start or restart the shortcut service.

After three consecutive failures, automatic retries stop. Check **Advanced diagnostics** for the error, then select **Restart** or restart SteamVR. If OpenVR stops responding, DangoFBT keeps tracking but waits for the old session to finish before allowing another connection. If it stays blocked, restart DangoFBT. See **Settings → Logs** for the error history.

## Open DangoFBT in the SteamVR dashboard

In DangoFBT, go to **Settings → Behaviour → Desktop** and turn on **SteamVR overlay app**. Select **DangoFBT** in the SteamVR dashboard.

On Windows and Linux X11, the tab mirrors the desktop window, including its current page, language, and 3D view. Use the trigger to click or drag, and use the SteamVR scroll control to move through lists. Use the PC for typing and for separate windows such as file pickers.

Choose **Float in World** on the DangoFBT tab to keep the window in view when you switch tabs or close the dashboard. Calibration instructions can appear alongside the floating window.

If DangoFBT is minimized or hidden in the system tray, opening the tab temporarily restores it. When the mirror is no longer visible in SteamVR, capture stops and the desktop window returns to the taskbar or tray. A window that was already open stays open.

When you quit SteamVR, the dashboard tab and calibration guide close. They wait for you to start SteamVR again before reconnecting.

Native Wayland sessions do not support this window capture. The [Flatpak](#flatpak-on-linux) waits for a tracker driver connection before registering the tab.

The overlay app is off by default. The in-VR calibration guide is on by default. You can change either switch independently without restarting SteamVR.

- **SteamVR overlay app.** Adds the dashboard tab and tracker alerts. Turn it off to use only the calibration guide. The helper then exits when you finish or dismiss the guide.
- **In-VR calibration guide.** Shows movement cues and measurement controls in the headset when the dashboard is closed. Turning it off leaves the measurement running on the desktop.

On Windows, access denied or three consecutive failures pause the overlay. After correcting the problem, turn the affected switch off and back on, or restart SteamVR.

With both off, DangoFBT runs the helper only when you explicitly [check your skeleton in VR](#check-your-skeleton-in-vr). Tracker output and controller shortcuts work independently.

When you enable **SteamVR overlay app**, the headset shows an alert if a tracker disconnects or reconnects and stays that way for two seconds. HID trackers are excluded by default. Turn on **Include HID trackers** to receive their alerts, or turn off **Tracker offline alerts** to silence disconnects and reconnects for all trackers.

**Low battery alerts for trackers** is a separate switch, on by default for all trackers including HID. A tracker that drops to 20% battery triggers one alert and must reach 25% before the next one.

Alerts appear below the center of your view when no calibration is in progress. They disappear after five seconds and do not take input.

## Switching tracker drivers

Run SteamVR once to create its OpenVR configuration. SteamVR can be in any Steam library. The SlimeVR driver is optional.

Windows Setup offers two choices:

- **Install / update and enable.** Registers the bundled driver and disables the SlimeVR driver. This is the default on first install. If registration needs to change while SteamVR is running, close SteamVR and select **Retry** in DangoFBT, or restart DangoFBT later.
- **Keep existing SteamVR driver unchanged.** Default on upgrades. Setup keeps your current registration, including changes you made in **Settings → Add-on Maintenance**. If you choose this on first install, select **Register & Enable** in **Settings → Add-on Maintenance** when you want to enable the driver.

If DangoFBT is running, Setup closes it for the upgrade and restarts it afterwards. This briefly interrupts tracking. Setup reuses the driver directory when the DLL, manifest, and resources are unchanged. A changed driver goes in a separate directory so SteamVR can keep using the loaded DLL. DangoFBT checks the registered path on startup.

For the portable Windows or native Linux package, select **Settings → Add-on Maintenance → Register & Enable** after the first extraction. If an old driver still appears, select **Register & Enable** with SteamVR closed, then check **SteamVR Settings → Startup / Shutdown → Manage Add-ons** for `dangofbt`.

On Windows and native Linux, registering `dangofbt` removes old `slimevr_rust` registrations and disables both `slimevr_rust` and the `slimevr` driver. SteamVR keeps the SlimeVR driver files and registration. Use **Settings → Add-on Maintenance** to switch back, or run `steamvr-driver.ps1 -Action switch-official` on Windows or `steamvr-driver.sh switch-official` on Linux. Restart SteamVR after switching.

To unregister the driver without uninstalling DangoFBT, select **Settings → Add-on Maintenance → Unregister**. The Windows uninstaller restores the SlimeVR driver unless you kept the existing registration. For manual removal, run `unregister` with `-RestoreOfficial` or `--restore-official`. If you manage the SlimeVR driver's enabled state separately, pass `-KeepOfficialEnabled` or `--keep-official-enabled` when registering. Enabling both drivers can produce duplicate trackers.

## Measure height and fine-tune proportions in SteamVR

Open **VR mode** on the desktop or in the [SteamVR dashboard](#open-dangofbt-in-the-steamvr-dashboard). Choose height or AutoBone, start the measurement, and close the dashboard to see the instructions in the center of your view.

- **Height.** Rest either controller on the floor for half a second, flat or tip down. Keep it in view of the headset cameras if they track your controllers. When the picture changes, stand up slowly, look straight ahead, and hold still for a second. If the picture never changes, check the floor level in SteamVR and confirm that the controller stays tracked near the floor. The VR measurement updates your measured eye height and floor reference, clears any stored standing height, and scales the skeleton to match. Default profiles follow the standard stature curve, and customized profiles scale proportionally to preserve custom bone ratios. When eye height is still estimated, saving a standing height scales the estimated proportions in the same way and preserves custom bone ratios.
- **AutoBone.** Keep both heels down and follow the 40-second countdown. Stand still for 4 seconds, then take 8 seconds for two gentle squats. Keep your legs nearly straight and hinge forward at the hips toward each knee in turn, standing back up between sides for 6 seconds per side. Squat again for 8 seconds, return to your starting stance over 4 seconds, and hold still for the last 4 seconds. Use **Next** and **Previous** to compare foot slide and review the nine estimated lengths. Each length shows its previous value, proposed value, and how strongly the recording supports it.

Select **Apply Proportions** to update your profile. **Record Again** replaces the estimate with a new recording. **Discard** clears the estimate without changing your profile. **Close** leaves it available on the desktop.

Aim either controller at **Cancel** and release the trigger to stop. If the measurement fails, the panel shows the reason. Once the devices are ready, choose **Start over** to measure height again or **Record Again** to repeat the AutoBone routine.

## Check your skeleton in VR

Open **Check skeleton in VR** from the top bar of **Body Proportions** (**Height & legs**, **Manual**, **AutoBone**, or **Game offsets**) in the Windows or Linux package. Use the DangoFBT driver with SteamVR room setup complete. Check the floor level, put on your trackers, and complete a full reset and mounting calibration.

1. Choose **Joint measurements**, a joint, and the controller in your free hand. Close the dashboard and look down. The cyan skeleton follows DangoFBT's physical pose before game offsets. Amber dots show estimated tracker positions.
2. The white dot starts at the controller's tracking origin. Adjust **Contact point** until it sits where the controller touches your body. The axes turn with the controller. Check the point against a known surface before measuring.
3. Hold the dot against the joint and squeeze that controller's trigger. Reopen the dashboard and read **Last measurement**. A positive difference means the contact point was higher than the joint. The game can also receive the trigger.
4. Keep the same controller and contact point. For a limb, mark both ends on the same side, such as the left knee and left ankle, then measure the other side to compare lengths. For shoulder or hip width, mark the matching left and right joints. For your torso, stand upright and mark the top of the upper chest and the bottom of the pelvis (**Hip**). Torso scaling preserves the relative lengths of the five spine segments.
5. Lift the controller away and repeat each contact at least three times. DangoFBT uses the median of the last five readings per point. **Stable** means every point has at least three readings and the widest spread is at most 1 cm. It measures repeatability, so check the contact point even if the result is stable.
6. Review the proposed values and the left and right measurements. DangoFBT averages the two sides when both are available. It skips a change if the sides differ by more than 4 cm, a point varies by more than 2 cm, a contact is over 15 cm from its joint, or a length would change by more than 25%. Use **Clear marks** to start over.
7. Turn on **Preview proportions in VR** to compare the proposed skeleton in pink with your current skeleton in cyan. This temporarily replaces the game and binding layers without changing tracking. Confirm the changes and choose **Apply proportions** to save them. Limb lengths apply to both sides even if you measured only one.

Use the layer switches to compare your cyan physical skeleton with the dashed pink game skeleton and yellow binding points. Enable **Use game offsets** and save the adjustments you want to compare first. The yellow points show DangoFBT's targets, including those without a route. VRChat fits the avatar to those targets, so its feet can land elsewhere. Measuring a joint always uses the physical skeleton, even if you hide it.

As you turn your head, DangoFBT reuses overlay slots from parts of the skeleton outside both eyes’ fields of view. A bone stays visible if either eye can see even part of it. If SteamVR still runs short of slots, measuring tools, binding points and the legs of both skeletons take priority. After closing other overlays, stop and restart the VR check to pick up the freed slots.

You can adjust body proportions, game offsets, or any other settings in real time while the VR check stays active globally across the app. On wide **Body Proportions** tabs, the VR check controls dock beside the active editor and share the right pane with **3D preview**. Switching to **3D preview** or navigating away to another page (such as **Settings**) keeps the VR overlay running and shows a compact single-row bar along the bottom of the window—away from the window title bar buttons—with live readings, quick layer toggles, **Show panel**, and **Stop VR check**. Selecting **Show panel** outside a docked **Body Proportions** tab (or on narrow windows) opens the VR check controls in a floating dialog until you hide the panel or select **Stop VR check**.

VR check starts in **Free tape (hold trigger)** so you can immediately measure an arbitrary 3D span, such as hip width, shoulder width, or limb length. If you plan to apply the measurement to your skeleton, select the target bone before measuring. Changing the target bone resets the tape session and clears existing readings, so select the next bone before pulling the trigger again. Close the dashboard, hold the controller's trigger at point A, and move to point B while watching the golden 3D ruler segment and midpoint centimeter readout in the headset. Release the trigger to lock the 3D distance, vertical ΔY, and horizontal span. Taps shorter than 2 cm are ignored. With a target bone selected, apply the measured distance directly from the panel.

To record a strap location, choose **Tracker position** and the segment the tracker is assigned to. Place the dot at the center of the case, squeeze the trigger, and select **Save tracker position**. The green dot and the desktop preview follow that point as the segment turns. The position belongs to the segment in your user profile. Measure again after moving the strap, or select **Use estimated position**. This changes the preview, not mounting rotation, joint locations, or game output.

If you move or turn the play space with OVR Advanced Settings, the skeleton, controller dot, and marks follow SteamVR's standing origin together. The measurements still use your physical floor and joints.

**Stop VR check** closes the overlay. Hiding the panel, switching to **3D preview**, or navigating to other pages keeps the overlay running globally. Switching joints keeps marks for the same controller and contact point. A reset or change of proportions clears the marks while keeping the live overlay active. Switching profiles ends the check.

## Guided calibration in a headset

Start SteamVR and open DangoFBT. Under **Settings → Resets**, choose **Guided** for **Step mounting algorithm**. Clear space for a step, run a full reset, and start mounting calibration. Close the dashboard and keep facing forward. The guide follows the headset even if you minimize DangoFBT. Wait for the cue before moving. See [Step mounting](../README.md#step-mounting) for the movement sequence.

For step mounting, only Guided opens the panel. The left third shows the 3D example and the right side shows instructions in the current DangoFBT language. The example plays once and holds a key pose. With Windows animations off, it shows that pose immediately. If the controllers are unavailable, the panel keeps showing the instructions and you can use the desktop controls.

Point either controller at a button. Press and release the trigger while the same button is highlighted. Moving off the button cancels the press. The game can also receive the trigger, so use the controls when it is safe to do so. The SteamVR binding editor shows the pointing and selection actions in SteamVR's own language.

- **Replay movement.** Plays the example again. Measurement continues on its own clock.
- **Redo movement.** Clears the current movement and gives you time to get ready. Earlier movements stay recorded.
- **Start new calibration.** Ends the current attempt immediately. After the countdown, calibration starts from the first movement.
- **Full Reset.** Stops the attempt and resets your standing reference after the countdown. Face forward, lower your arms, and stand still. Select **Start new calibration** when you are ready to recalibrate.
- **Exit.** Cancels a running attempt or dismisses the result. DangoFBT and the game stay open.

The countdown uses your mounting or full reset delay, with a minimum of three seconds. **Cancel** stops the countdown without resuming an interrupted measurement.

When calibration succeeds for every part and there is no left and right warning, the panel briefly shows **Done!** and closes automatically. If saving mounting resets is enabled, DangoFBT waits for the save to finish. Otherwise the calibration applies to the current session.

If some parts did not calibrate, open **Details** for the reason and a movement to try. **Remeasure missing parts** starts a countdown and measures only those parts. Keep the same trackers and assignments. If the panel flags left and right, check which foot you moved first. You can authorize a swap on the next step. DangoFBT swaps only if the same pairs still appear reversed. You can cancel the authorization or undo a swap. After exchanging roles, run a full reset and start a new calibration.

**Pause measurement** leaves tracking on. Resume with the same equipment. Guided repeats the current movement and keeps completed fits. Height needs a fresh steady pose. AutoBone excludes the pause from its recording.

Partial results and warnings stay open for 20 seconds after your last selection. If a mounting save takes longer than three seconds, the controls return. If writing fails, correct the storage problem and select **Retry save**.

If the overlay stops responding, DangoFBT restarts it. The measurement continues, but any reset countdown is canceled. Stop moving until the cue returns or check the desktop for the current step.

Choose **Display** to adjust distance, vertical offset, size, or background opacity. **Previous** and **Next** switch settings. Use **−** and **+** to adjust the current value, or **Restore defaults** to reset all four. Changes apply immediately and carry over to the next session. **Back** returns to the previous page. Opening the controls does not pause the measurement.

**Display → Pin in room** keeps the guide in place when you turn your head. Hold the trigger over the title, move the controller, and release. Choose **Follow head** to bring the guide back. The setting persists, but each new SteamVR session places the guide in front of you again.

## Hand and finger tracking

You can use finger sensors while holding a compatible controller, use a glove on its own, or do one of each. The bundled driver switches each hand independently when a controller connects or disconnects.

**Wrist direction.** The bundled driver reads the [OpenXR palm pose](https://github.com/KhronosGroup/OpenXR-Docs/blob/main/specification/sources/chapters/extensions/ext/ext_palm_pose.adoc) from each [SteamVR controller model](https://github.com/ValveSoftware/openvr/wiki/Render-Model-Reference). Check the skeleton with your index fingers extended. The hands should point along your fingers, even when the laser pointer aims elsewhere. If the model lacks a palm pose, DangoFBT uses its OpenXR grip orientation or the controller preset. This works without changing your OpenXR runtime.

The default wrist position, controller rays and measurement probes stay in place. Custom wrist offsets follow the hand axes. If you used the controller as your glove reference before updating, repeat **Glove calibration** with the new wrist direction.

1. Check that your tracked controller or wrist IMU is assigned to the correct hand. Assign at least one finger sensor on that side. Run **Full Reset**. For pose mounting, run **Fingers Calibration** within two minutes. **Toes Calibration** is a separate action and does not change foot mounting.
2. Open **Glove calibration** on Home or in **VR mode**. Hold your fingers straight through the first countdown, then make a fist for the second. A tracked controller takes priority as the wrist reference. Keep the same reference through both captures. Repeat after moving the sensors or changing the reference. Clearing the fit restores the standard finger response.
3. In **Settings → Bone Routing → Arms**, enable **SteamVR / Monado** for **Left hand** or **Right hand** and confirm. You can do this with automatic routing and **Controller Tracking Fallback** enabled. The fingers follow their hand. Do not enable a separate tracker for each joint.

### Choosing sensor positions

**One IMU per finger.** Start with the middle segment of each long finger (**Medial**) and the thumb segment between the palm and tip (**Proximal**). That takes five IMUs per hand with a controller, or six with a wrist IMU instead. Assign each sensor to the segment it sits on. DangoFBT estimates the other two segments from the bend relative to the wrist. The fingers spread at the base, and the calibrated thumb turns toward the palm as you close your hand.

**Two IMUs per finger.** Add a second sensor to the segment you need to move independently. For example, a sensor on the tip (**Distal**) distinguishes a bent fingertip from a straight one at the same knuckle angle. You can add it to just the thumb and index finger. Repeat glove calibration after changing the layout. Both measured segments guide the missing one. If a sensor stops sending rotations for more than 200 ms, the remaining sensor drives the estimate until updates resume.

### SteamVR output

**With a controller.** DangoFBT combines the measured rotations with the controller's [31-bone skeleton](https://github.com/ValveSoftware/openvr/wiki/Hand-Skeleton). Missing joints use controller data first. If a measured segment would bend or twist beyond its joint limit, the driver adjusts the unmeasured joints leading to it on that finger. The controller keeps its position, wrist pose, buttons, sticks, vibration, and tracking level. Pausing, removing the route, or losing the last finger sensor releases the skeleton back to the controller.

Mixed tracking requires a Windows or Linux x64 controller driver that registers a hand skeleton through OpenVR `IVRDriverInput_003` or `_004`. Assign a finger sensor and route that hand to SteamVR. When a controller connects on the same side, DangoFBT remembers the pairing for the next SteamVR startup, even if the glove is still off. Ordinary body tracking, controllers alone, and standalone gloves do not start the skeleton hook.

If the controller registered its skeleton before DangoFBT could see it, the desktop app tells you which controller to turn off and back on. If the message stays, start SteamVR with that controller off, then turn it on. A controller without a compatible skeleton keeps its original input.

Removing the last finger assignment on a side or turning off that hand's SteamVR output restores native input and clears the pairing. Briefly disconnecting the glove or controller keeps the pairing. Controller tracking fallback uses a separate pose hook.

**Without a controller.** DangoFBT supplies a virtual hand. One or two IMUs per finger give **Partial** tracking. **Full** requires live rotations from the wrist IMU and all 15 finger segments on that hand. A stale or missing segment drops the hand to Partial. If all finger data stops, the virtual skeleton disconnects.

### Controller tracking fallback

With **Controller Tracking Fallback** on, losing optical tracking and disconnecting a controller have different effects:

- **Controller connected but out of view.** Fingers calibrated against the controller use the last known alignment with the wrist IMU, or the forearm IMU if the wrist is unavailable. Without either reference, those joints return to controller input until tracking recovers.
- **Controller position.** Finger sensors alone cannot recover position. Upper-arm and forearm IMUs without a wrist IMU provide position estimates for up to 250 ms with just the headset as a reference, or 500 ms with a torso IMU. Add a wrist IMU for full arm fallback.
- **Controller disconnected.** A virtual hand takes over only if a wrist IMU and at least one finger sensor are live on that side. Without a wrist IMU, finger output on that side waits for the controller to reconnect.
- **Controller reconnected.** The virtual hand steps aside and finger tracking returns to the controller. The other hand keeps its own input source.

### VRChat finger tracking

Use VRChat in SteamVR mode. The bundled hand profile binds the raw pose and `SkeletonLeftHand` and `SkeletonRightHand` actions. For a physical controller, keep its own VRChat bindings, including the skeleton action for that side. You do not need OSC or custom avatar parameters for fingers.

VRChat uses the `WithoutController` skeleton to animate the avatar. With **Full** tracking, [VRChat detects pinches](https://creators.vrchat.com/platforms/pc/steamvr-drivers/) from the fingertip positions. In **Settings → Controls → Accurate**, check that your thumb and index finger meet when you pinch. Face your left palm toward your head and pinch your left thumb and index finger to open the menu. Avoid binding an extra click to that gesture.

## Adjust virtual tracker positions

If the physical preview matches your movements but the avatar does not, open **Body Proportions → Game offsets** or **Settings → Bone Routing → Edit game offsets**. Choose **Foot output position** first. In VRChat's full-body calibration view, adjust **Game proportions** for the legs, torso, then arms. Align the white trackers with the avatar's joints before confirming in VRChat. Sit or squat to check the result.

Use **Binding point offsets** only if an individual tracker still needs to move. Each layer has its own switch. Check the route for the selected point. The same adjustment follows that point to SteamVR or VRChat OSC, including when you switch outputs. SteamVR exposes the adjusted tracker to any game that uses it.

1. Click a ring or solid dot to open **Binding point offsets** for that body part and side. The larger ring marks your selection. The preview includes all eight points, even those without a route. If two points overlap, drag to rotate the skeleton or use the buttons beside it. Turn on **Close-up** to isolate one point.
2. Move the solid preview dot up to 15 cm in either direction on each axis. Turn off **Link both sides** to adjust one side. Both axes turn with the segment. For example, positive **Up / down** at the knee moves the point toward the hip, even when you raise your thigh.
3. Use the quick **Full Reset**, **Yaw Reset**, and **Mounting Calibration** buttons in the editor header at any time without discarding your unsaved draft.
4. Turn on **Use game offsets** to try changes in the game as you drag, and switch it off to compare with the original positions. Select **Save offsets** to keep the values for this user profile, or **Cancel** to discard unsaved changes. Navigating away with unsaved edits prompts you to **Save & switch**, **Discard & switch**, or **Cancel**. You can switch back to the game or close the SteamVR dashboard without leaving the editor.
5. Recalibrate full-body tracking in the game after changing the output positions. Keep the same settings while playing.

**Foot Shift** in **Body Proportions** sets the ankle's position relative to the knee and turns with the shin. A foot binding offset starts from the selected **Foot output position** and turns with the foot. **Foot output position** defaults to **Ankle center (Recommended)** (`head`), with **Instep near ankle** (30% from the ankle toward the ball of the foot) and **Classic forefoot (SlimeVR)** as alternatives, and applies even when **Use game offsets** is off. If your ankle is in the right place but the game binds the foot tracker too far forward, change **Foot output position** or adjust **Forward / back** on the foot instead of changing **Foot Shift**.

Game offsets leave your physical skeleton, VMC output, and motion recordings unchanged.

### Adjust game proportions

In VRChat's **Height** mode, turn on **Game proportions** and turn off **Binding point offsets**. Compare the pink game skeleton with your physical pose. **Knee height**, **Ankle height**, **Ankle forward / back**, **Chest length**, and **Elbow position** each allow adjustments from -10 to +10 cm. Start with small changes and check **Live** before you save.

- **Leg proportions.** Adjust **Total leg length** (75% to 125%). Longer legs shorten the torso by the same amount when standing. Try **Knee raised**. Setting **Knee height** to +3 cm moves 3 cm from the thigh to the shin without changing the total.
- **Ankle offsets.** By default, **Ankle height** and **Ankle forward / back** move the game ankle along the shin's local axes. If the ankle already lines up with the avatar, choose the tracker-only option. The same two values then move just the foot tracker and turn with the foot. Try flexing your ankle. The dot should move relative to the shin while the game knee and ankle stay in place.
- **Torso proportions.** Adjust **Torso length** (75% to 125%) independently of leg length to shift the hip, knees, and ankles together without forcing knee bend. Increase **Chest length** to move length from the waist to the chest. **Hip width** changes the spacing between the tops of the legs. **Shoulder width** moves the starting points of the arms.
- **Hip tracker.** In the torso section, drag from the center between the leg roots (0%, the default) through the pelvis (50%) to the lower back (100%). The first half follows the hip. Above 50%, the tracker moves up the lower waist and gradually picks up its rotation. At 100%, it sits halfway up that segment and follows the hip and lower waist equally. The leg roots stay in place.
- **Chest tracker.** Choose upper chest, center or lower chest. The preset sets the lower chest's share of rotation to 0%, 50% or 100% respectively. You can then change that weight without moving the reference. Bend forward to compare the rotations. To move just the tracker toward the front of the avatar, use **Binding point offsets → Chest → Forward / back**. That offset turns with the selected rotation. Changing **Chest length** instead also changes how the waist bends.
- **Arm proportions.** Adjust **Total arm length** if the avatar's reach differs from yours. Increase **Elbow position** to move length from the upper arm to the forearm. Compare **Bent arms** and **Reach**. When the wrist is beyond reach, the game arm extends toward it and the editor shows the gap while the controller stays in place. If wrist tracking drops out, that elbow moves back to the physical pose over a short transition, and moves back when tracking returns.

Try shifting your weight, taking a step, and kneeling. DangoFBT prioritizes a planted foot or a supporting knee and reduces the adjustment if the contacts conflict.

- With skating correction on, the game skeleton uses the corrected sole motion. A foot that slides and reverses direction does not take your weight just because it pauses briefly.
- A raised leg follows the new proportions. As the foot lands, it takes your weight gradually.
- When both the knee and foot support your weight, the game skeleton keeps the measured distance between them. As you lift the foot, the shin returns to its adjusted length without pulling the knee off the floor.

Turn **Binding point offsets** back on to move each tracker relative to its adjusted segment. Resetting proportions leaves those offsets intact.

### Save proportions for a VRChat avatar

Enable **Receive avatar information** under **Settings → VRChat OSC**. DangoFBT can then select a profile by avatar even if you send trackers through SteamVR.

Avatars use the general binding offsets by default. To fit one avatar, turn on its own binding offsets and adjust the points before saving. This saves all eight points as a set. Turn the option off and save to follow the general offsets again. The layer switches and foot output position stay shared.

- **Save for this avatar.** Saves the proportions, chest and hip references, ankle offset mode and any avatar-specific binding offsets. Shared edits stay in the draft until you save them.
- **Edit general proportions.** Lets you change the default without deleting the current avatar's settings. After saving, an avatar with its own proportions still uses them.
- **Saved avatar profiles.** Copies proportions into the draft or deletes a saved set. Deleting the active set restores the general proportions.
- **Switching avatars.** Save before switching avatars because a switch discards unsaved edits. An unknown avatar uses the general proportions. **Clear recognition** returns to those proportions without deleting any saved set or turning off reception. Use it if you disconnect a manually configured client.

Check **Last saved in VRChat** and select **Read again** after changing VRChat settings. **Height** fits the avatar by stature rather than arm span. In [VRChat IK 2.0](https://docs.vrchat.com/docs/ik-20-features-and-options#lock-types), **Lock Head** and **Lock Hip** use only the chest tracker's rotation, while **Lock Both** also uses its position. These settings do not disable DangoFBT adjustments. Enable **Game proportions** and **Use game offsets** before recalibrating inside VRChat. Static standing shifts are absorbed by VRChat's standing calibration, so changes show mainly when sitting, squatting, or kneeling.

## Using VRChat OSC with SteamVR

Leave **Receive avatar information** on and **OSC trackers** off in **Settings → VRChat OSC** to use SteamVR trackers and see VRChat's avatar ID and eye height. Enable OSC in VRChat's Action Menu. In Automatic mode, DangoFBT also asks the selected VRChat client for the current avatar ID if it missed the change event. If the client does not provide it, switch avatars to send a new event.

Leave **Network mode** on **Automatic** to share VRChat with other OSC apps. DangoFBT asks the OS for a free UDP input port and advertises it through [OSCQuery](https://docs.vrchat.com/docs/oscquery). Check the input port in the status panel. The number in the `DangoFBT-...` service name is the HTTP discovery port, not the UDP input port. VRChat usually listens on `9000`. DangoFBT sends to the port VRChat advertises.

If you configured VRChat or a router to send to a fixed port, choose **Manual** under **Advanced settings**. Set **Port In** to the destination of those messages and **Port Out** to VRChat's listening port. The manual defaults are `9001` and `9000`. Switching to Automatic keeps these values for the next time you choose Manual.

When multiple clients advertise different OSC ports on the same computer, an unrelated source port cannot identify the selected client. DangoFBT uses its OSCQuery result or an event from the selected port. If discovery loses the client, DangoFBT clears its avatar. Manual UDP has no disconnect event, and an unchanged avatar can stay silent.

Enable **Allow Sending Head and Wrist VR Tracking OSC Data** under **Tracking & IK** in VRChat. A dash means the corresponding tracking data is missing or stale.

- **Headset height (tracking space).** The headset's current Y coordinate. It measures height above the floor only if the tracking origin is on the floor.
- **Distance between wrists.** The straight-line distance between the two tracked wrist positions, not the avatar's arm span.
- **Avatar eye height (scaled).** The avatar's current scale. Crouching lowers the headset reading without changing the avatar's scale.

**Use OSC only** stops the driver's virtual trackers without disconnecting headset or controller input. **Use SteamVR only** stops OSC tracker output, including yaw alignment, without disabling avatar information. Both choices preserve per-bone assignments and VMC. In manual mode, check the assignments for the selected output.

On Windows and Linux, the tracking checklist links to VRChat OSC settings when the driver is connected and both tracker outputs are enabled. Automatic routing gives SteamVR priority for shared body parts. Manual mode warns before sending a body part twice. The app checks its own routes, not trackers from other SteamVR drivers or OSC senders.

## Windows socket conflicts

A leftover file named `%TEMP%\DangoFBTRpc` or `%TEMP%\SlimeVRRpc` can cause Windows error `10048` even when no server is running. DangoFBT listens on the primary `DangoFBTRpc` socket and the compatibility `SlimeVRRpc` socket at the same time. Set `DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT=1` to disable the compatibility listener.

On startup, DangoFBT automatically detects and removes confirmed stale sockets and reuses the default path. If an ordinary file blocks `%TEMP%\DangoFBTRpc` or stale socket cleanup fails, DangoFBT leaves ordinary files untouched and listens on `%TEMP%\dangofbt\DangoFBTRpc`. Check the `desktop-ipc` log to see both bound paths.

The bundled `dangofbt` driver checks `DangoFBTRpc` first (including `%TEMP%\DangoFBTRpc` and `%TEMP%\dangofbt\DangoFBTRpc`) and falls back to `SlimeVRRpc` (including legacy `%TEMP%\slimevr-rust\SlimeVRRpc`). Restart SteamVR after updating the driver. For a client that checks only the default path, close DangoFBT, rename the conflicting ordinary file, and restart DangoFBT.

A live listener on the primary socket still blocks startup. A live listener on `SlimeVRRpc` logs a non-fatal warning while `DangoFBTRpc` continues serving. Set `DANGOFBT_SOCKET_DIR` (or `SLIMEVR_SOCKET_DIR`) to restrict discovery and binding to one directory.

## Flatpak on Linux

Start SteamVR once to create `openvrpaths.vrpath`. Close SteamVR, launch DangoFBT (`dev.dangovr.DangoFBT`), then start SteamVR again. If you use Steam in both environments, run SteamVR once in each. DangoFBT checks each existing registry on startup, installs or repairs the `dangofbt` driver beside it, and removes any legacy Flatpak-owned `slimevr_rust` directory (marked by `.slimevr-rust-flatpak`) without touching a `slimevr` installation.

| Steam installation | OpenVR directory |
|---|---|
| Native | `$XDG_CONFIG_HOME/openvr` on the host, normally `~/.config/openvr` |
| Flatpak | `~/.var/app/com.valvesoftware.Steam/.config/openvr` or `~/.var/app/com.valvesoftware.Steam/config/openvr` |

Automatic Flatpak registration leaves the SlimeVR driver unchanged. **Register** in **Settings → Add-on Maintenance** also asks a running SteamVR instance to enable `dangofbt` and disable `slimevr` and `slimevr_rust`. If SteamVR was closed, check that only one driver is enabled after starting it.

Choose **Unregister** before uninstalling or to stop automatic registration for both installations. **Register** restores it. Restart SteamVR after changing registrations. The Flatpak needs write access to the OpenVR directories, not the full Steam library or host command execution.

## Developer reference

### Reference implementations

- **Bindings provider.** Implemented in `crates/dangofbt-bindings-provider/src/lib.rs` (five actions and press-edge handling) and `crates/dangofbt-bindings-provider/resources/` (the SteamVR action manifest and controller profiles), modeled on upstream [`SlimeVR-Server` at `10c9c5fb`](https://github.com/SlimeVR/SlimeVR-Server/tree/10c9c5fb/bindings-provider).
- **Tracker driver.** Implemented in `crates/dangofbt-openvr-driver/` (`cpp/openvr_adapter.cpp` and `cpp/driver_ffi.h` for the C++ ABI adapter, `src/` for the Rust core, and `resources/` for manifests and input profiles). Upstream [SlimeVR-OpenVR-Driver at `7e6a3a4b`](https://github.com/SlimeVR/SlimeVR-OpenVR-Driver/tree/7e6a3a4b3264f2b7dba01bde289c2aa23a370ad6) also uses SolarXR FlatBuffers over `AF_UNIX` (SolarXR `64f3850`), while the [v6.0.0 driver](https://github.com/SlimeVR/SlimeVR-OpenVR-Driver/blob/v6.0.0/src/bridge/BridgeClient.cpp) sends Protobuf. Compare individual messages with the [DangoFBT wire contract](SOLARXR_RPC.md).

### Overlay CLI preview and testing

The desktop app and the VR panel share one executable. Passing `--overlay` starts a separate process without opening another desktop window, so you can preview a cue while DangoFBT is running.

From the Linux package directory, render a 3D cue without SteamVR to exercise the graphics adapter and bundled fonts. Replace `--preview cue.png` with `--show` to check the panel in a running headset.

```sh
echo '{"locale":"zh-Hans","prompt":{"title":"浅屈膝一次","detail":"脚跟贴地，站直后保持片刻。"},"motion":"Bend","buttons":[]}' | ./DangoFBT --overlay --preview cue.png
```

To check placement without starting a calibration, run this command in PowerShell from the packaged app folder while SteamVR is running. The sample disappears after ten seconds.

```powershell
.\DangoFBT.exe --overlay --show "DangoFBT" "Can you read this with the dashboard closed?"
```

To check regional glyphs on Windows, save the JSON from the Linux example as `cue.json` in UTF-8 and run `cmd /c ".\DangoFBT.exe --overlay --preview cue.png < cue.json"` from PowerShell. The `zh-Hans` title should show two horizontal strokes on the right side of 浅. The PNG captures the NSH layout on the default adapter. Use a headset to check placement and SteamVR blending.

For a development build, run `nsh build crates/dangofbt-overlay/ui --out target/overlay-ui` from the repository root. Copy `target/overlay-ui/bundle.js` to `overlay.js` beside the desktop executable. The Windows and Linux packages already include it.

To test both hands without changing calibration, pipe a sample panel to `--show`. It prints the selected action and closes on selection or after 30 seconds. Replace `--show` with `--preview cue.png` to save the key pose without SteamVR.

```powershell
'{"prompt":{"title":"Controller test","detail":"Point and release the trigger."},"motion":"Step","buttons":[{"action":"Retry","label":"Start new calibration"},{"action":"FullReset","label":"Full Reset"},{"action":"Exit","label":"Exit"}]}' | .\DangoFBT.exe --overlay --show | Out-Host
```

### Controller shortcut lifecycle

Only Windows and Linux builds include the OpenVR input library and controller resources. Other platforms omit the shortcut controls.

The host watches for `vrserver` and opens a background OpenVR session on a dedicated thread. It registers the **DangoFBT** name and logo and identifies the desktop process under `dev.dangovr.dangofbt.bindings-provider`. This key keeps existing bindings separate from the desktop startup registration (`dev.dangovr.dangofbt.server`). The startup setting reuses the live OpenVR connection or opens a temporary utility session.

The input thread polls at about 30 Hz. Each active rising edge submits one engine command. Mounting calibration follows the configured method, and feet-only calibration targets the left and right feet. Pause and resume reads the engine's current pause state. Quitting SteamVR releases the session so the next SteamVR process gets fresh action handles. The tracker driver continues using the desktop IPC listener.

Desktop OpenVR calls stay on the input thread or, when no input session exists, a temporary utility thread. Live startup changes wait up to two seconds for a reply. If SteamVR reports an error or does not reply, check the setting in SteamVR before trying again. DangoFBT does not overwrite the startup setting on disk after a failed live request.

The host checks for stalled initialization after 40 seconds and stalled input after five seconds. Stopping waits up to 250 ms for the worker. A native crash inside the OpenVR library can still terminate the desktop process.

### Tracker driver architecture

The OpenVR tracker driver builds as a separate DLL or `.so` loaded by `vrserver`. It uses Valve's [`openvr_driver.h` driver API](https://github.com/ValveSoftware/openvr/blob/master/docs/Driver_API_Documentation.md) for `HmdDriverFactory`, `IServerTrackedDeviceProvider`, and `ITrackedDeviceServerDriver`. Those C++ interfaces live in a thin adapter (`crates/dangofbt-openvr-driver/cpp/openvr_adapter.cpp`), while Rust owns the SolarXR client, transform and routing logic, device state, and reconnect lifecycle. Plain data crosses the C ABI. Blocking IPC stays out of `RunFrame`, the latest pose is retained for tracker activation, and all workers stop before driver unload. Activated virtual trackers submit poses from IPC RX without waiting for `RunFrame`, while tracker registration and battery property writes stay on the main `RunFrame` thread.

- **Server to SteamVR.** Use `BoneRoutingSettingsResponse` to decide which virtual trackers are active. Use `SkeletonUpdate` for output orientation, tail position, and optional linear and angular velocity. Use `BoneBatteryUpdate` for battery state. Keep tracker serials (such as `human://WAIST`) stable across releases so SteamVR role assignments persist.
- **SteamVR to server.** After the handshake, a dedicated worker polls HMDs, controllers, and physical trackers every 2 ms on Windows and Linux independently of `RunFrame`, skipping missed polls. For each device, a change in pose, velocity, tracking state, or tracking origin sends the next available sample immediately. Identical snapshots refresh the server every 20 ms. Controllers managed by fallback keep their native callback sequence. Keep our own virtual trackers out of this input and apply controller offsets only once. Test recentering, tracking loss, reconnect, and unload with real devices.
- **OpenVR TPS.** The first pose counts, then only changes in position or orientation count. A stationary device can stay online at 0 TPS. Even small changes from noise or prediction count, so TPS does not measure the hardware sample rate.
- **Compatibility and performance.** The host serves primary `DangoFBTRpc` alongside non-fatal compatibility `SlimeVRRpc` with little-endian total-length framing and the existing `driver_protocol`, cross-negotiating `DGFB` (`0x4447_4642`) and legacy `SLRS` (`0x534C_5253`) driver extensions. The host also supports the SolarXR `slimevr` driver. For performance comparisons, run both drivers separately with the same host, trackers, and refresh rate, then compare CPU use, IPC wakeups, pose update intervals, and P95 and P99 latency from solver output to OpenVR pose submission.

### Packaging notes

Stage the OpenVR library, tracker driver (manifest, platform binary, and resources), calibration overlay on Windows and Linux, and platform tools alongside the `nsh package` output. Match the manifest, folder, and `driver_<id>` binary names. The Windows installer updates `external_drivers` in `openvrpaths.vrpath` in one write and checks the result. `VR_PATHREG_OVERRIDE` selects an alternate registry. Unregister only DangoFBT and its legacy ID. Retain notices for any upstream code or assets reused and bundle [Valve's OpenVR SDK license](https://github.com/ValveSoftware/openvr/blob/master/LICENSE) with the SDK material. For signing and staging, see the [Release runbook](RELEASE_RUNBOOK.md). Before shipping, complete the [SteamVR release acceptance](RELEASE_RUNBOOK.md#steamvr-release-acceptance) checks.
