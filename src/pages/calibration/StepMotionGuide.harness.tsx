import { colorScheme, host, mount, setColorScheme, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { Button } from "../../ui";
import { StepMotionGuide } from "./StepMotionGuide";

const motions = ["Stand", "Step", "Bend", "ReachLeft", "ReachRight", "Heels", "Arms", "Lean", "HingeShift"] as const;
type Motion = typeof motions[number];
const motion = signal<Motion>("Step");
const labels = {
  Stand: "Stand upright with both feet flat and arms down. Stay still.",
  Step: NativeI18n.format("en", "step_mounting-motion-Step-description", null),
  HingeShift: "Hinge at the hips, straighten up and shift your weight without stepping.",
  ReachLeft: "Turn slightly left and bend forward toward your left knee, then stand upright. Keep both feet flat.",
  ReachRight: "Turn slightly right and bend forward toward your right knee, then stand upright. Keep both feet flat.",
  Bend: "Make a shallow knee bend with your hips back, knees forward and feet flat, then stand upright. Stay still.",
  Heels: "Lift both heels, keeping your toes on the floor, then lower your heels. Stay still.",
  Arms: "Raise both straight arms forward and up, then lower them to your sides. Stay still.",
  Lean: "Tip your torso forward at your hips, keeping your feet flat, then stand upright with your arms down. Stay still.",
};

host.on<Motion>("motion", (next) => motion.set(next));

mount(() => (
  <Window id="main" title="Movement examples">
    <View class="flex-1 gap-4 bg-background p-4">
      <View class="flex-row flex-wrap gap-2">
        <Each of={motions} key={(name) => name}>
          {(name) => <Button label={name()} onPress={() => motion.set(name())} />}
        </Each>
        <Button label="Light / dark" onPress={() => setColorScheme(colorScheme() === "dark" ? "light" : "dark")} />
      </View>
      <View class="w-full max-w-96 self-center gap-2">
        <Text class="text-(length:--type-base) text-foreground">{labels[motion()]}</Text>
        <StepMotionGuide motion={motion()} label={labels[motion()]} t={(key, args) => NativeI18n.format("en", key, args)} />
      </View>
    </View>
  </Window>
));
