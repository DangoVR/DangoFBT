import { Text, type JSX } from "nsh";
import { Link } from "nsh/base";
import { COMMUNITY_URL, DOCS_BASE_URL } from "../brand";
import { focusRing } from "./styles";

/** Structured localization output from FluentI18n.formatRich. */
export type UiLocaleSpan =
  | { kind: "Text" | "Bold"; text: string }
  | { kind: "DocsLink"; label: string; path?: string | null }
  | { kind: "DiscordLink"; label: string }
  | { kind: "ExternalLink"; label: string; tag: string };

export type RichLocalizedTextProps = {
  spans: readonly UiLocaleSpan[];
  /** Relative documentation destination for pathless docs spans. */
  docsPath?: string;
  /** Trusted destinations supplied by the feature for its named Fluent link slots. */
  externalLinks?: Readonly<Record<string, string | undefined>>;
  /** Handles app paths in externalLinks. Absolute resource URLs go to the system. */
  onNavigate?: (path: string) => void;
  class?: string;
};

const docsSite = DOCS_BASE_URL;
const discord = COMMUNITY_URL;

function renderSpan(span: UiLocaleSpan, props: RichLocalizedTextProps): JSX.Element {
  switch (span.kind) {
    case "Text":
      return <Text>{span.text}</Text>;
    case "Bold":
      return <Text class="font-semibold">{span.text}</Text>;
    case "DocsLink":
    case "DiscordLink":
    case "ExternalLink": {
      const href = span.kind === "DocsLink" ? `${docsSite}/${(span.path ?? props.docsPath ?? "").replace(/^\/+/, "")}`
        : span.kind === "DiscordLink" ? discord
        : props.externalLinks?.[span.tag];
      if (!href) return <Text>{span.label}</Text>;
      const appPath = !/^(?:[a-z][a-z\d+.-]*:|\/\/)/i.test(href);
      if (appPath && !props.onNavigate) return <Text>{span.label}</Text>;
      return (
        <Link
          href={href}
          openWith={appPath ? "app" : "system"}
          onOpen={appPath ? (event) => props.onNavigate?.(event.href) : undefined}
          hitSlop={8}
          accessibilityLabel={span.label}
          class={`${focusRing} cursor-pointer text-ring hover:opacity-85 active:opacity-75`}
        >
          <Text class="underline">{span.label}</Text>
        </Link>
      );
    }
  }
}

/** Renders translated spans in source order and keeps links independently focusable. */
export function RichLocalizedText(props: RichLocalizedTextProps) {
  return (
    <Text class={`text-foreground ${props.class ?? ""}`}>
      <Each of={props.spans}>
        {(span) => (
          <Text>{renderSpan(span(), props)}</Text>
        )}
      </Each>
    </Text>
  );
}
