import { Text } from "nsh";
import { Button as BaseButton } from "nsh/base";

interface ButtonProps {
  label: string;
  variant: "primary" | "secondary" | "tool";
  maxWidth: number;
  onPress: () => void;
}

export function Button(props: ButtonProps) {
  return (
    <BaseButton
      accessibilityLabel={props.label}
      onPress={props.onPress}
      class={`group flex-1 min-w-0 rounded-[11px] border-[3px] border-transparent hover:border-foreground focus-visible:border-foreground active:bg-foreground ${
        props.variant === "primary" ? "bg-primary" : "bg-secondary"
      }`}
      style={{ maxWidth: props.maxWidth, paddingHorizontal: props.variant === "tool" ? 2 : 5 }}
    >
      <Text
        adjustsFontSizeToFit
        minimumFontScale={0.32}
        class={`flex-1 text-center font-semibold group-active:text-primary-foreground ${
          props.variant === "primary" ? "text-primary-foreground" : "text-foreground"
        }`}
        style={{ fontSize: props.variant === "tool" ? 17 : 22, textAlignVertical: "center" }}
      >
        {props.label}
      </Text>
    </BaseButton>
  );
}
