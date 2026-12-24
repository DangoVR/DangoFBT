# Bundled SteamVR integration

Start DangoFBT before or after SteamVR. On Windows and Linux, controller shortcuts connect when SteamVR starts and reconnect when it restarts. DangoFBT stays open when SteamVR exits unless you enable **Close with SteamVR** under **Settings → Behavior → Desktop**. VRChat OSC, VMC and BVH work without SteamVR.

On Windows, the dashboard, calibration guide and controller shortcuts wait for SteamVR’s compositor and connect one at a time. Tracking can start before these features are ready.

If **Settings → Logs** shows “Access is denied” for `vrserver`, run Steam, SteamVR and DangoFBT under the same Windows account without **Run as administrator**. Exit DangoFBT and restart SteamVR before opening your game again. Restarting the game alone can leave it waiting for the same SteamVR session.

## Bind controller buttons

With SteamVR and DangoFBT running, open **SteamVR Settings → Controllers → Manage Controller Bindings**. Select **DangoFBT** with the three-color dango logo.

Choose a controller and edit its bindings. You can assign yaw reset, full reset, mounting calibration, feet-only mounting calibration, or pause/resume tracking. The action names follow SteamVR’s language, independently of the desktop language. Existing bindings keep working under the same application key.

If DangoFBT is missing, open **Settings → Maintenance → SteamVR controller shortcuts** in DangoFBT. Turn on **Enable automatically with SteamVR** or expand **Advanced diagnostics** to check the status and start or restart the shortcut service.

After three consecutive failures, automatic retries stop. Check **Advanced diagnostics** for the error, then select **Restart** or restart SteamVR. If OpenVR stops responding, DangoFBT keeps tracking but waits for the old session to finish before allowing another connection. If it stays blocked, restart DangoFBT. See **Settings → Logs** for the error history.

## Open DangoFBT in the SteamVR dashboard

Select **DangoFBT** in the SteamVR dashboard. On Windows and Linux X11, the tab mirrors the desktop window, including its current page, language and 3D view. Use the trigger to click or drag and the SteamVR scroll control to move through lists. Use the PC for typing and for separate windows such as file pickers.

Choose **Float in World** on the DangoFBT tab to keep the window in view when you switch tabs or close the dashboard. Calibration instructions can appear alongside the floating window.

If DangoFBT is minimized or hidden in the system tray, opening the tab temporarily restores it. When the mirror is no longer visible in SteamVR, capture stops and the desktop window returns to the taskbar or tray. A window that was already open stays open.

When you quit SteamVR, the dashboard tab and calibration guide close. They wait for you to start SteamVR again before reconnecting.

Native Wayland sessions do not support this window capture. The [Flatpak](#flatpak-on-linux) waits for a tracker driver connection before registering the tab.

**Settings → Behavior → Desktop** has two independent switches. Both are on by default and take effect without restarting SteamVR.

- **SteamVR overlay app** adds the dashboard tab and tracker alerts. Turn it off to use only the calibration guide. The helper then exits when you finish or dismiss the guide.
- **In-VR calibration guide** shows movement cues and measurement controls in the headset when the dashboard is closed. Turning it off leaves the measurement running on the desktop.

On Windows, access denied or three consecutive failures pause the overlay. After correcting the problem, turn the affected switch off and back on or restart SteamVR.

With both off, DangoFBT runs the helper only when you explicitly [check your skeleton in VR](#check-your-skeleton-in-vr). Tracker output and controller shortcuts work independently.

When no calibration is in progress, a tracker disconnect or recovery lasting two seconds triggers a brief alert. A tracker that drops to 20% battery triggers one alert and must reach 25% before the next one. Alerts expire after five seconds and do not take input.

## Switching tracker drivers

Run SteamVR once to create its OpenVR configuration. SteamVR can be in any Steam library. The SlimeVR driver is optional.

Windows Setup offers two choices:

- **Install / update and enable** registers the bundled driver and disables the SlimeVR driver. This is the default on first install. If registration needs to change while SteamVR is running, close SteamVR and select **Retry** in DangoFBT, or restart DangoFBT later.
- **Keep existing SteamVR driver unchanged** is the default on upgrades. Setup keeps your current registration, including changes you made in **Settings → Maintenance**. If you choose this on first install, use **Register** in Maintenance when you want to enable the driver.

If DangoFBT is running, Setup closes it for the upgrade and restarts it afterwards. This briefly interrupts tracking. Setup reuses the driver directory when the DLL, manifest and resources are unchanged. A changed driver goes in a separate directory so SteamVR can keep using the loaded DLL. DangoFBT checks the registered path on startup.

For the portable Windows or native Linux package, select **Settings → Maintenance → Register** after the first extraction. If an old driver still appears, use **Register** with SteamVR closed, then check **SteamVR Settings → Startup / Shutdown → Manage Add-ons** for `dangofbt`.

On Windows and native Linux, registering `dangofbt` removes old `slimevr_rust` registrations and disables both `slimevr_rust` and the `slimevr` driver. SteamVR keeps the SlimeVR driver files and registration. Use **Settings → Maintenance** to switch back, or run `steamvr-driver.ps1 -Action switch-official` on Windows or `steamvr-driver.sh switch-official` on Linux. Restart SteamVR after switching.

To unregister the driver without uninstalling DangoFBT, use **Settings → Maintenance → Unregister**. The Windows uninstaller restores the SlimeVR driver unless you kept the existing registration. For manual removal, use `unregister` with `-RestoreOfficial` or `--restore-official`. If you manage the SlimeVR driver's enabled state separately, pass `-KeepOfficialEnabled` or `--keep-official-enabled` when registering. Enabling both drivers can produce duplicate trackers.

## Measure height and fine-tune proportions in SteamVR

Open **VR Mode** on the desktop or in the [SteamVR dashboard](#open-dangofbt-in-the-steamvr-dashboard). Choose height or AutoBone, start the measurement and close the dashboard to see the instructions in the center of your view.

- **Height:** Rest either controller on the floor for half a second, flat or tip down. Keep it in view of the headset cameras if they track your controllers. When the picture changes, stand up slowly, look straight ahead and hold still for a second. If the picture never changes, check the floor level in SteamVR and make sure the controller stays tracked near the floor. The measurement updates eye height and the floor reference. It keeps your standing height and bone lengths.
- **AutoBone:** Keep both heels down. Follow the 40-second countdown. Stand still for 4 seconds, then take 8 seconds for two gentle squats. Reach toward each knee in turn, standing back up between sides (6 seconds per side). Squat again for 8 seconds, return to your starting stance over 4 seconds and hold still for the last 4 seconds. Use **Next** and **Previous** to compare foot slide and review the nine estimated lengths. Each length shows its previous value, proposed value and how strongly the recording supports it.

Select **Apply Proportions** to update your profile. **Record Again** replaces the estimate with a new recording. **Discard** clears the estimate without changing your profile. **Close** leaves it available on the desktop.

Aim either controller at **Cancel** and release the trigger to stop. If the measurement fails, the panel shows the reason. Once the devices are ready, choose **Start over** to measure height again or **Record Again** to repeat the whole AutoBone routine.

## Check your skeleton in VR

Open **Check skeleton in VR** from the top bar of **Body proportions** (**Height & legs**, **Manual**, **AutoBone**, or **Game offsets**) in the Windows or Linux package. Use the DangoFBT driver with SteamVR room setup complete. Check the floor level, put on your trackers and complete a full reset and mounting calibration.

1. Choose **Joint measurements**, a joint and the controller in your free hand. Close the dashboard and look down. The cyan skeleton follows DangoFBT’s physical pose, before game offsets. Amber dots show estimated tracker positions.
2. The white dot starts at the controller’s tracking origin. Adjust **Contact point** until it sits where the controller touches your body. The axes turn with the controller. Check the point against a known surface before measuring.
3. Hold the dot against the joint and squeeze that controller’s trigger. Reopen the dashboard and read **Last measurement**. A positive difference means the contact point was higher than the joint. The game can also receive the trigger.
4. Keep the same controller and contact point. For a limb, mark both ends on the same side, such as the left knee and left ankle. Measure the other side to compare lengths. For shoulder or hip width, mark the corresponding left and right joints. For your torso, stand upright and mark the top of the upper chest and the bottom of the pelvis (**Hip**). Torso scaling preserves the relative lengths of the five spine segments.
5. Lift the controller away and repeat each contact at least three times. DangoFBT uses the median of the last five readings per point. **Stable** means every point has at least three readings and the widest spread is at most 1 cm. It measures repeatability, so check the contact point even if the result is stable.
6. Review the proposed values and the left and right measurements. DangoFBT averages the two sides when both are available. It skips a change if the sides differ by more than 4 cm, a point varies by more than 2 cm, a contact is over 15 cm from its joint or a length would change by more than 25%. Use **Clear marks** to start over.
7. Turn on **Preview proportions in VR** to compare the proposed skeleton in pink with your current skeleton in cyan. This temporarily replaces the game and binding layers without changing tracking. Confirm the changes and choose **Apply proportions** to save them. Limb lengths apply to both sides even if you measured only one.

Use the layer switches to compare your cyan physical skeleton with the dashed pink game skeleton and yellow binding points. Enable **Use game offsets** and save the adjustments you want to compare first. The points show the target positions, including those without a route. Measuring a joint always uses the physical skeleton, even if you hide it.

You can adjust body proportions or game offsets in real time while the VR check stays active across workspace tabs. On wide windows, the VR check controls dock beside the active editor and share the right pane with **3D preview**; switching to **3D preview** keeps the VR overlay running and shows a compact bar with live readings and quick layer switches. On narrow windows, closing the floating panel (or selecting **Hide panel**) keeps the VR check running in the same bar until you select **Stop VR check**.

To measure any arbitrary 3D span (such as hip width, shoulder width, or limb length), switch to **Free tape**. Close the dashboard, hold the controller’s trigger at point A, move to point B while watching the golden 3D ruler segment and midpoint centimetre readout in the headset, and release the trigger to lock the 3D distance, vertical ΔY, and horizontal span (taps shorter than 2 cm are ignored). Select a target bone length to apply the measured distance directly.

To record a strap location, choose **Tracker position** and the segment the tracker is assigned to. Place the dot at the center of the case, squeeze the trigger, then choose **Save tracker position**. The green dot and the desktop preview follow that point as the segment turns. The position belongs to the segment in your user profile. Measure again after moving the strap, or choose **Use estimated position**. This changes the preview, not mounting rotation, joint locations or game output.

If you move or turn the play space with OVR Advanced Settings, the skeleton, controller dot and marks follow SteamVR’s standing origin together. The measurements still use your physical floor and joints.

**Stop VR check** closes the overlay. Hiding the panel or switching to **3D preview** keeps the overlay running. Switching joints keeps marks for the same controller and contact point. A reset or change of proportions clears the marks while keeping the live overlay active. Switching profiles or leaving the Body Proportions workspace ends the check.

## Guided calibration in a headset

Start SteamVR and open DangoFBT. Under **Settings → Resets**, choose **Guided** for **Step mounting algorithm**. Clear space for a step, do a full reset and start mounting calibration. Close the dashboard and keep facing forward. The guide follows the headset even if you minimize DangoFBT. Wait for the cue before moving. See [Step mounting](../README.md#step-mounting) for the movement sequence.

For step mounting, only Guided opens the panel. The left third shows the 3D example and the right side shows instructions in the current DangoFBT language. The example plays once and holds a key pose. With Windows animations off, it shows that pose immediately. If the controllers are unavailable, the panel keeps showing the instructions and you can use the desktop controls.

Point either controller at a button. Press and release the trigger while the same button is highlighted. Moving off the button cancels the press. The game can also receive the trigger, so use the controls when it is safe to do so. The SteamVR binding editor shows the pointing and selection actions in SteamVR’s own language.

- **Replay movement** plays the example again. Measurement continues on its own clock.
- **Redo movement** clears the current movement and gives you time to get ready. Earlier movements stay recorded.
- **Start new calibration** ends the current attempt immediately. After the countdown, calibration starts from the first movement.
- **Full Reset** stops the attempt and resets your standing reference after the countdown. Face forward, lower your arms and stand still. Select **Start new calibration** when you are ready to recalibrate.
- **Exit** cancels a running attempt or dismisses the result. DangoFBT and the game stay open.

The countdown uses your mounting or full reset delay, with a minimum of three seconds. **Cancel** stops the countdown without resuming an interrupted measurement.

When calibration succeeds for every part and there is no left/right warning, the panel briefly shows **Done!** and closes automatically. If saving mounting resets is enabled, DangoFBT waits for the save to finish. Otherwise the calibration applies to the current session.

If some parts did not calibrate, open **Details** for the reason and a movement to try. **Remeasure missing parts** starts a countdown and measures only those parts. Keep the same trackers and assignments. If the panel flags left and right, check which foot you moved first. You can authorize a swap on the next step. DangoFBT swaps only if the same pairs still appear reversed. You can cancel the authorization or undo a swap. After exchanging roles, do a full reset and start a new calibration.

**Pause measurement** leaves tracking on. Resume with the same equipment. Guided repeats the current movement and keeps completed fits. Height needs a fresh steady pose. AutoBone excludes the pause from its recording.

Partial results and warnings stay open for 20 seconds after your last selection. If a mounting save takes longer than three seconds, the controls return. If writing fails, correct the storage problem and select **Retry save**.

If the overlay stops responding, DangoFBT restarts it. The measurement continues, but any reset countdown is canceled. Stop moving until the cue returns or check the desktop for the current step.

Choose **Display** to adjust distance, vertical offset, size or background opacity. **Previous** and **Next** switch settings. Use **−** and **+** to adjust the current value, or **Restore defaults** to reset all four. Changes apply immediately and carry over to the next session. **Back** returns to the previous page. Opening the controls does not pause the measurement.

**Display → Pin in room** keeps the guide in place when you turn your head. Hold the trigger over the title, move the controller and release. Choose **Follow head** to bring the guide back. The setting persists, but each new SteamVR session places the guide in front of you again.

The desktop and the VR panel share one executable. `--overlay` starts a separate process without opening another desktop window. You can preview a cue while DangoFBT is running.

From the Linux package directory, render a 3D cue without SteamVR. This exercises the graphics adapter and the bundled fonts. Replace `--preview cue.png` with `--show` to check the panel in a running headset.

```sh
echo '{"locale":"zh-Hans","prompt":{"title":"浅屈膝一次","detail":"脚跟贴地，站直后保持片刻。"},"motion":"Bend","buttons":[]}' | ./DangoFBT --overlay --preview cue.png
```

To check placement without starting a calibration, run this in PowerShell from the packaged app folder with SteamVR running. The sample disappears after ten seconds.

```powershell
.\DangoFBT.exe --overlay --show "DangoFBT" "Can you read this with the dashboard closed?"
```

To check regional glyphs on Windows, save the JSON from the Linux example as `cue.json` in UTF-8 and run `cmd /c ".\DangoFBT.exe --overlay --preview cue.png < cue.json"` from PowerShell. The `zh-Hans` title should show two horizontal strokes on the right side of 浅. The PNG captures the NSH layout on the default adapter. Use a headset to check placement and SteamVR blending.

For a development build, run `nsh build crates/dangofbt-overlay/ui --out target/overlay-ui` from the repository root. Copy `target/overlay-ui/bundle.js` to `overlay.js` beside the desktop executable. The Windows and Linux packages already include it.

To test both hands without changing calibration, pipe a sample panel to `--show`. It prints the selected action and closes on selection or after 30 seconds. Use `--preview cue.png` instead of `--show` to save the key pose without SteamVR.

```powershell
'{"prompt":{"title":"Controller test","detail":"Point and release the trigger."},"motion":"Step","buttons":[{"action":"Retry","label":"Start new calibration"},{"action":"FullReset","label":"Full Reset"},{"action":"Exit","label":"Exit"}]}' | .\DangoFBT.exe --overlay --show | Out-Host
```

## Hand and finger tracking

You can use finger sensors while holding a compatible controller, use a glove on its own, or do one of each. The bundled driver switches each hand independently when a controller connects or disconnects.

1. Check that your tracked controller or wrist IMU is assigned to the correct hand. Assign at least one finger sensor on that side. Run **Full Reset**. For pose mounting, use **Fingers** within two minutes. **Toes** is a separate action and does not change foot mounting.
2. Open **Glove calibration** on Home or in VR Mode. Hold your fingers straight through the first countdown, then make a fist for the second. A tracked controller takes priority as the wrist reference. Keep the same reference through both captures. Repeat after moving the sensors or changing the reference. Clearing the fit restores the standard finger response.
3. In **Settings → Bone Routing → Arms**, enable **SteamVR / Monado** for **Left hand** or **Right hand** and confirm. You can do this with automatic routing and **Controller Tracking Fallback** enabled. The fingers follow their hand. Do not enable a separate tracker for each joint.

### Choosing sensor positions

**One IMU per finger:** Start with the middle segment of each long finger (**Intermediate**) and the thumb segment between the palm and tip (**Proximal**). That takes five IMUs per hand with a controller, or six with a wrist IMU instead. Assign each sensor to the segment it actually sits on. DangoFBT estimates the other two segments from the bend relative to the wrist. The fingers spread at the base, and the calibrated thumb turns toward the palm as you close your hand.

**Two IMUs per finger:** Add a second sensor to the segment you need to move independently. For example, a sensor on the tip (**Distal**) distinguishes a bent fingertip from a straight one at the same knuckle angle. You can add it to just the thumb and index finger. Repeat glove calibration after changing the layout. Both measured segments guide the missing one. If a sensor stops sending rotations for more than 200 ms, the remaining sensor drives the estimate until updates resume.

### SteamVR output

**With a controller**, DangoFBT combines the measured rotations with the controller's [31-bone skeleton](https://github.com/ValveSoftware/openvr/wiki/Hand-Skeleton). Missing joints use controller data first. If a measured segment would have to bend or twist beyond its joint limit, the driver adjusts the unmeasured joints leading to it on that finger. The controller keeps its position, wrist pose, buttons, sticks, vibration and tracking level. Pausing, removing the route or losing the last finger sensor releases the skeleton back to the controller.

Mixed tracking requires a Windows or Linux x64 controller driver that registers a hand skeleton through OpenVR `IVRDriverInput_003` or `_004`. Assign a finger sensor and route that hand to SteamVR. When a controller connects on the same side, DangoFBT remembers the pairing for the next SteamVR startup, even if the glove is still off. Ordinary body tracking, controllers alone and standalone gloves do not start the skeleton hook.

If the controller registered its skeleton before DangoFBT could see it, the desktop app tells you which controller to turn off and back on. If the message stays, start SteamVR with that controller off, then turn it on. A controller without a compatible skeleton keeps its original input.

Removing the last finger assignment on a side or turning off that hand's SteamVR output restores native input and clears the pairing. Briefly disconnecting the glove or controller keeps the pairing. Controller tracking fallback uses a separate pose hook.

**Without a controller**, DangoFBT supplies a virtual hand. One or two IMUs per finger give **Partial** tracking. **Full** requires live rotations from the wrist IMU and all 15 finger segments on that hand. A stale or missing segment drops the hand to Partial. If all finger data stops, the virtual skeleton disconnects.

### Controller tracking fallback

With **Controller Tracking Fallback** on, losing optical tracking and disconnecting a controller have different effects:

- **Controller connected but out of view:** Fingers calibrated against the controller use the last known alignment with the wrist IMU, or the forearm IMU if the wrist is unavailable. Without either reference, those joints return to controller input until tracking recovers.
- **Controller position:** Finger sensors alone cannot recover position. Upper-arm and forearm IMUs without a wrist IMU provide position estimates for up to 250 ms with just the headset as a reference, or 500 ms with a torso IMU. Add a wrist IMU for full arm fallback.
- **Controller disconnected:** A virtual hand takes over only if a wrist IMU and at least one finger sensor are live on that side. Without a wrist IMU, finger output on that side waits for the controller to reconnect.
- **Controller reconnected:** The virtual hand steps aside and finger tracking returns to the controller. The other hand keeps its own input source.

### VRChat finger tracking

Use VRChat in SteamVR mode. The bundled hand profile binds the raw pose and `SkeletonLeftHand` / `SkeletonRightHand` actions. For a physical controller, keep its own VRChat bindings, including the skeleton action for that side. You do not need OSC or custom avatar parameters for fingers.

VRChat uses the `WithoutController` skeleton to animate the avatar. With **Full** tracking, [VRChat detects pinches](https://creators.vrchat.com/platforms/pc/steamvr-drivers/) from the fingertip positions. In **Settings → Controls → Accurate**, check that your thumb and index finger meet when you pinch. Face your left palm toward your head and pinch your left thumb and index finger to open the menu. Avoid binding an extra click to that gesture.

## Adjust virtual tracker positions

If a game binds a tracker to the wrong spot, open the **Game offsets** tab in **Body proportions** (or **Settings → Bone Routing → Edit game offsets**). Start with zero offsets. Controls are grouped into **Game proportions** (Arm / Leg / Torso) and **Binding point offsets** (Chest / Hip / Knee / Foot / Elbow), each with its own layer switch beside the 3D skeleton preview. Check the route for the selected point. The same adjustment follows that point to SteamVR or VRChat OSC, including when you switch outputs. SteamVR exposes the adjusted tracker to any game that uses it.

1. Click a ring or solid dot to select the body part and side. The larger ring marks your selection. The preview includes all eight points, even those without a route. If two points overlap, drag to rotate the skeleton or use the buttons beside it. Turn on **Close-up** to isolate one point.
2. Move the solid preview dot up to 15 cm in either direction on each axis. Turn off **Link both sides** to adjust one side. Both axes turn with the segment. For example, positive **Up / down** at the knee moves the point toward the hip, even when you raise your thigh.
3. Use the quick **Full Reset**, **Yaw Reset**, and **Mounting Calibration** buttons in the preview header (or top card in Settings) at any time without discarding your unsaved draft.
4. Turn on **Use game offsets** to try changes in the game as you drag. Switch it off to compare with the original positions. **Save offsets** keeps the values for this user profile. **Cancel** discards unsaved changes; navigating away with unsaved edits prompts you to **Save & switch**, **Discard & switch**, or **Cancel**. You can switch back to the game or close the SteamVR dashboard without leaving the editor.
5. Recalibrate full-body tracking in the game after changing the output positions. Keep the same settings while playing.

**Foot Shift** in **Body proportions** sets the ankle’s position relative to the knee. It turns with the shin. A game binding offset starts at the end of the foot segment and turns with the foot. If your ankle is in the right place but the game binds the tracker too far forward, adjust **Forward / back** on the foot. Leave **Foot Shift** alone.

Game offsets leave your physical skeleton, VMC output and motion recordings unchanged.

### Adjust game proportions

In VRChat’s **Height** mode, turn on **Game proportions** and turn off **Binding point offsets**. Compare the pink game skeleton with your physical pose. **Knee height**, **Chest length** and **Elbow position** each allow adjustments from −10 to +10 cm. Start with small changes and check **Live** before you save.

- **Leg proportions**. Adjust **Total leg length** (75–125%). Longer legs shorten the torso by the same amount when standing. Try **Knee raised**. Setting **Knee height** to +3 cm then moves 3 cm from the thigh to the shin without changing the total.
- **Torso proportions**. Increase **Chest length** to move length from the waist to the chest. **Hip width** changes the spacing between the tops of the legs. **Shoulder width** moves the starting points of the arms.
- **Arm proportions**. Adjust **Total arm length** if the avatar’s reach differs from yours. Increase **Elbow position** to move length from the upper arm to the forearm. Compare **Bent arms** and **Reach**. When the wrist is beyond reach, the game arm extends toward it and the editor shows the gap. The controller stays in place. If wrist tracking drops out, that elbow moves back to the physical pose over a short transition. The reverse happens when tracking returns.

Try shifting your weight, taking a step and kneeling. DangoFBT prioritizes a planted foot or a supporting knee and reduces the adjustment if the contacts conflict.

- With skating correction on, the game skeleton uses the corrected sole motion. A foot that slides and reverses direction does not take your weight just because it pauses briefly.
- A raised leg follows the new proportions. As the foot lands, it takes your weight gradually.
- When both the knee and foot support your weight, the game skeleton keeps the measured distance between them. As you lift the foot, the shin returns to its adjusted length without pulling the knee off the floor.

Turn **Binding point offsets** back on to move each tracker relative to its adjusted segment. Resetting proportions leaves those offsets intact.

### Save proportions for a VRChat avatar

Enable **Receive avatar information** under **Settings → VRChat OSC**. When DangoFBT recognizes the avatar, choose **Save for this avatar** to keep a separate set of proportions. This works even if you send trackers through SteamVR. The switches and all eight binding offsets remain shared across avatars in your user profile.

- **Save for this avatar** saves the seven proportions. Changes to shared switches and binding offsets stay in the draft until you save those too.
- **Edit general proportions** lets you change the default without deleting the current avatar’s settings. After saving, an avatar with its own proportions still uses them.
- Open **Saved avatar profiles** to copy proportions into the draft or delete a saved set. Deleting the active set restores the general proportions.
- Save before switching avatars. A switch discards unsaved edits. An unknown avatar uses the general proportions. **Clear recognition** returns to those proportions without deleting any saved set or turning off reception. Use it if you disconnect a manually configured client.

Check **Last saved in VRChat** and use **Read again** after changing VRChat settings. **Height** fits the avatar by stature rather than arm span. In [VRChat IK 2.0](https://docs.vrchat.com/docs/ik-20-features-and-options#lock-types), **Lock Head** and **Lock Hip** use only the chest tracker’s rotation. **Lock Both** also uses its position. These settings do not disable DangoFBT adjustments. Enable **Game proportions** and **Use game offsets** before recalibrating inside VRChat; static standing shifts are absorbed by VRChat's standing calibration, so the change shows mainly when sitting, squatting, or kneeling.

## Using VRChat OSC with SteamVR

Leave **Receive avatar information** on and **OSC trackers** off in **Settings → VRChat OSC** to use SteamVR trackers and see VRChat's avatar ID and eye height. Enable OSC in VRChat's Action Menu. In Automatic mode, DangoFBT also asks the selected VRChat client for the current avatar ID if it missed the change event. If the client doesn't provide it, switch avatars to send a new event.

Leave **Network mode** on **Automatic** to share VRChat with other OSC apps. DangoFBT asks the OS for a free UDP input port and advertises it through [OSCQuery](https://docs.vrchat.com/docs/oscquery). Check the input port in the status panel. The number in the `DangoFBT-…` service name is the HTTP discovery port, not the UDP input port. VRChat usually listens on `9000`. DangoFBT sends to the port VRChat advertises.

If you configured VRChat or a router to send to a fixed port, choose **Manual** under **Advanced**. Set **Port In** to the destination of those messages and **Port Out** to VRChat's listening port. The manual defaults are `9001` and `9000` respectively. Switching to Automatic keeps these values for the next time you choose Manual.

When multiple clients advertise different OSC ports on the same computer, an unrelated source port cannot identify the selected client. DangoFBT uses its OSCQuery result or an event from the selected port. If discovery loses the client, DangoFBT clears its avatar. Manual UDP has no disconnect event, and an unchanged avatar can stay silent.

Enable **Allow Sending Head and Wrist VR Tracking OSC Data** under **Tracking & IK** in VRChat. A dash means the corresponding tracking data is missing or stale.

- **Headset height (tracking space)** is the headset's current Y coordinate. It measures height above the floor only if the tracking origin is on the floor.
- **Distance between wrists** measures the straight line between the two tracked wrist positions, not the avatar's arm span.
- **Avatar eye height (scaled)** reflects the avatar's current scale. Crouching lowers the headset reading without changing the avatar's scale.

**Use OSC only** stops the driver's virtual trackers without disconnecting headset or controller input. **Use SteamVR only** stops OSC tracker output, including yaw alignment, without disabling avatar information. Both choices preserve per-bone assignments and VMC. In manual mode, check the assignments for the selected output.

On Windows and Linux, the tracking checklist links to VRChat OSC settings when the driver is connected and both tracker outputs are enabled. Automatic routing gives SteamVR priority for shared body parts. Manual mode warns before sending a body part twice. The app checks its own routes, not trackers from other SteamVR drivers or OSC senders.

## Windows socket conflicts

A file named `%TEMP%\DangoFBTRpc` (or compatibility `%TEMP%\SlimeVRRpc`) can cause Windows error `10048` even when no server is running. DangoFBT listens concurrently on primary `DangoFBTRpc` and non-fatal compatibility `SlimeVRRpc` (disableable via `DANGOFBT_DISABLE_SLIMEVR_IPC_COMPAT=1`). DangoFBT probes `IO_REPARSE_TAG_AF_UNIX` via `FindFirstFileW` (before falling back to handle open) so older Windows 10 builds also identify stale sockets reliably, and reuses the default path after removing a confirmed stale socket. If an ordinary file blocks `%TEMP%\DangoFBTRpc` or removing a stale socket fails, it leaves any ordinary file intact and listens on `%TEMP%\dangofbt\DangoFBTRpc`. The `desktop-ipc` log shows both bound paths.

The bundled `dangofbt` driver checks `DangoFBTRpc` first (including `%TEMP%\DangoFBTRpc` and `%TEMP%\dangofbt\DangoFBTRpc`) and falls back to `SlimeVRRpc` (including legacy `%TEMP%\slimevr-rust\SlimeVRRpc`). Restart SteamVR after updating the driver. For a client that only checks the default path, close the server, rename the conflicting ordinary file, then restart the server. A live listener on the primary socket still blocks startup; a live listener on `SlimeVRRpc` is logged non-fatally while `DangoFBTRpc` continues serving. Setting `DANGOFBT_SOCKET_DIR` (or `SLIMEVR_SOCKET_DIR`) restricts discovery and binding to that directory.

## Flatpak on Linux

Start SteamVR once to create `openvrpaths.vrpath`. Close SteamVR, launch DangoFBT (`dev.dangovr.DangoFBT`), then start SteamVR again. If you use Steam in both environments, run SteamVR once in each. DangoFBT checks each existing registry on startup, installs or repairs the `dangofbt` driver beside it, and cleans up any legacy Flatpak-owned `slimevr_rust` directory (identified by `.slimevr-rust-flatpak`) without ever touching a `slimevr` installation.

| Steam installation | OpenVR directory |
|---|---|
| Native | `$XDG_CONFIG_HOME/openvr` on the host, normally `~/.config/openvr` |
| Flatpak | `~/.var/app/com.valvesoftware.Steam/.config/openvr` or `~/.var/app/com.valvesoftware.Steam/config/openvr` |

Automatic Flatpak registration leaves the SlimeVR driver unchanged. **Register** in **Settings → Maintenance** also asks a running SteamVR instance to enable `dangofbt` and disable `slimevr` and `slimevr_rust`. If SteamVR was closed, check that only one driver is enabled after starting it.

Choose **Unregister** before uninstalling or to stop automatic registration for both installations. **Register** restores it. Restart SteamVR after changing registrations. The Flatpak needs write access to the OpenVR directories, not the full Steam library or host command execution.

## Reference implementations

- **Bindings provider:** [`SlimeVR-Server` at `10c9c5fb`](https://github.com/SlimeVR/SlimeVR-Server/tree/10c9c5fb/bindings-provider). `src/main.cpp` defines the five actions and their press-edge behavior; `src/resources/` defines the SteamVR action manifest and controller profiles.
- **Tracker driver:** [SlimeVR-OpenVR-Driver at `7e6a3a4b`](https://github.com/SlimeVR/SlimeVR-OpenVR-Driver/tree/7e6a3a4b3264f2b7dba01bde289c2aa23a370ad6) uses SolarXR FlatBuffers over `AF_UNIX`, as does DangoFBT. See `BridgeClient.cpp`, `VRDriver.cpp` and `TrackerDevice.cpp`. That revision uses SolarXR `64f3850`; compare individual messages with the [DangoFBT wire contract](SOLARXR_RPC.md). The [v6.0.0 driver](https://github.com/SlimeVR/SlimeVR-OpenVR-Driver/blob/v6.0.0/src/bridge/BridgeClient.cpp) sends Protobuf instead.

## Controller shortcut lifecycle

Only Windows and Linux builds include the OpenVR input library and controller resources. Other platforms omit the shortcut controls.

The host watches for `vrserver` and opens a background OpenVR session on a dedicated thread. It registers the **DangoFBT** name and logo and identifies the desktop process under `dev.dangovr.dangofbt.bindings-provider`. This key keeps existing bindings separate from the desktop startup registration (`dev.dangovr.dangofbt.server`). The startup setting reuses the live OpenVR connection or opens a temporary utility session.

The input thread polls at about 30 Hz. Each active rising edge submits one engine command. Mounting calibration follows the configured method; feet-only calibration targets the left and right feet. Pause/resume reads the engine’s current pause state. Quitting SteamVR releases the session; the next SteamVR process gets fresh action handles. The tracker driver still uses the desktop IPC listener.

Desktop OpenVR calls stay on the input thread or, when no input session exists, a temporary utility thread. Live startup changes wait up to two seconds for a reply. If SteamVR reports an error or does not reply, check the setting in SteamVR before trying again. DangoFBT does not overwrite the startup setting on disk after a failed live request.

The host checks for stalled initialization after 40 seconds and stalled input after five seconds. Stopping waits up to 250 ms for the worker. A native crash inside the OpenVR library can still terminate the desktop process.

## Tracker driver: Rust core with a thin C++ ABI boundary

Build a separate OpenVR driver DLL/`.so` loaded by `vrserver`. Use Valve's [`openvr_driver.h` driver API](https://github.com/ValveSoftware/openvr/blob/master/docs/Driver_API_Documentation.md) for `HmdDriverFactory`, `IServerTrackedDeviceProvider` and `ITrackedDeviceServerDriver`. Keep those C++ interfaces and callbacks in a thin adapter; Rust owns the SolarXR client, transform and routing logic, device state, and reconnect lifecycle. Pass plain data across the C ABI. Keep blocking IPC out of `RunFrame`, retain the latest pose for tracker activation, and stop all workers before driver unload. Submit poses for activated virtual trackers from IPC RX without waiting for `RunFrame`; register trackers and write battery properties on the main `RunFrame` thread.

- **Server → SteamVR:** use `BoneRoutingSettingsResponse` to decide which virtual trackers are active. Use `SkeletonUpdate` for output orientation, tail position and optional linear/angular velocity; use `BoneBatteryUpdate` for battery state. Keep tracker serials (`human://WAIST`, etc.) stable across releases so SteamVR role assignments persist.
- **SteamVR → server:** after the handshake, a dedicated worker polls HMDs, controllers and physical trackers every 2 ms on Windows and Linux, independently of `RunFrame`. It skips missed polls. For each device, a change in pose, velocity, tracking state or tracking origin sends the next available sample immediately. Identical snapshots refresh the server every 20 ms. Controllers managed by fallback keep their native callback sequence. Keep our own virtual trackers out of this input and apply controller offsets only once. Test recentering, tracking loss, reconnect and unload with real devices.
- **OpenVR TPS:** the first pose counts, then only changes in position or orientation count. A stationary device can stay online at 0 TPS. Even small changes from noise or prediction count, so TPS does not measure the hardware sample rate.
- **Compatibility and performance:** serve primary `DangoFBTRpc` alongside non-fatal compatibility `SlimeVRRpc` with little-endian total-length framing and the existing `driver_protocol`, cross-negotiating `DGFB` (`0x4447_4642`) and legacy `SLRS` (`0x534C_5253`) driver extensions. The host also supports the SolarXR `slimevr` driver. For performance comparisons, run both drivers separately with the same host, trackers and refresh rate. Compare CPU use, IPC wakeups, pose update intervals and P95/P99 latency from solver output to OpenVR pose submission.

## Release assembly and acceptance

Stage the OpenVR library, tracker driver (manifest, platform binary and resources) and platform tools alongside the `nsh package` output. The desktop app embeds the controller profiles, action manifest and artwork. Include the calibration overlay on Windows and Linux. Create the final archive and installer from the staged tree.

Match the manifest, folder and `driver_<id>` binary names. The Windows installer updates `external_drivers` in `openvrpaths.vrpath` in one write and checks the result. `VR_PATHREG_OVERRIDE` selects an alternate registry. Unregister only DangoFBT and its legacy ID. Retain the notices for any upstream code or assets reused and bundle [Valve's OpenVR SDK license](https://github.com/ValveSoftware/openvr/blob/master/LICENSE) with the SDK material.

The release gate is a clean SteamVR installation: install the package, see valid virtual tracker poses, bind and trigger all five actions, restart both processes, upgrade without losing role or binding assignments, and uninstall without removing a separately installed upstream driver. Validate this on each shipped SteamVR target before calling it supported.
