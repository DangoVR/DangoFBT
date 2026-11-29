import { split, Text, View, type TextProps, type ViewProps } from "nsh";

export function Card(props: ViewProps) {
  const [own, rest] = split(props, ["class", "children"]);
  return <View {...rest} class={`gap-4 rounded-(--radius) border border-border bg-card p-4 text-card-foreground ${own.class ?? ""}`}>{own.children}</View>;
}

export function CardHeader(props: ViewProps) {
  const [own, rest] = split(props, ["class", "children"]);
  return <View {...rest} class={`gap-1 ${own.class ?? ""}`}>{own.children}</View>;
}

export function CardTitle(props: TextProps) {
  const [own, rest] = split(props, ["class", "children"]);
  return <Text {...rest} role="header" class={`font-semibold text-(length:--type-base) text-card-foreground ${own.class ?? ""}`}>{own.children}</Text>;
}

export function CardDescription(props: TextProps) {
  const [own, rest] = split(props, ["class", "children"]);
  return <Text {...rest} class={`text-(length:--type-sm) text-muted-foreground ${own.class ?? ""}`}>{own.children}</Text>;
}

export function CardContent(props: ViewProps) {
  const [own, rest] = split(props, ["class", "children"]);
  return <View {...rest} class={`gap-3 ${own.class ?? ""}`}>{own.children}</View>;
}

export function CardFooter(props: ViewProps) {
  const [own, rest] = split(props, ["class", "children"]);
  return <View {...rest} class={`flex-row flex-wrap items-center gap-2 border-t border-border pt-3 ${own.class ?? ""}`}>{own.children}</View>;
}
