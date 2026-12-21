import { Text, View, type JSX } from "nsh";
import { Link } from "nsh/base";
import { focusRing } from "./styles";

export type MarkdownInline =
  | { readonly kind: "text"; readonly text: string }
  | { readonly kind: "bold"; readonly text: string }
  | { readonly kind: "italic"; readonly text: string }
  | { readonly kind: "code"; readonly text: string }
  | { readonly kind: "link"; readonly label: string; readonly href: string };

export type MarkdownBlock =
  | { readonly kind: "heading"; readonly level: 1 | 2 | 3; readonly inlines: readonly MarkdownInline[] }
  | { readonly kind: "paragraph"; readonly inlines: readonly MarkdownInline[] }
  | { readonly kind: "blockquote"; readonly inlines: readonly MarkdownInline[] }
  | { readonly kind: "list"; readonly ordered: boolean; readonly items: readonly (readonly MarkdownInline[])[] }
  | { readonly kind: "divider" };

export interface MarkdownTextProps {
  content: string;
  class?: string;
}

const SAFE_HTTPS_URL_RE = /^https:\/\/[^\s<>]+$/i;

export function isSafeExternalHref(raw: string): boolean {
  const trimmed = raw.trim();
  return SAFE_HTTPS_URL_RE.test(trimmed);
}

/**
 * Precomputes matching `(` -> `)` positions per line in a single O(n) pass so
 * inline link parsing never rescans or lets one malformed link suppress later links.
 */
function buildMatchingParens(input: string): Int32Array {
  const matches = new Int32Array(input.length);
  matches.fill(-1);
  const stack: number[] = [];
  for (let idx = 0; idx < input.length; idx += 1) {
    const ch = input[idx]!;
    if (ch === "(") {
      stack.push(idx);
    } else if (ch === ")") {
      const openIdx = stack.pop();
      if (openIdx !== undefined) {
        matches[openIdx] = idx;
      }
    } else if (ch === "\n" || ch === "\r") {
      stack.length = 0;
    }
  }
  return matches;
}

/**
 * Parses safe inline Markdown (`**bold**`, `*italic*`, `` `code` ``, `[label](https://...)`)
 * in strictly linear O(n) time via delimiter lookahead caching and precomputed paren matches.
 * Non-HTTPS link schemes degrade safely to plain text.
 */
export function parseInlineMarkdown(input: string): MarkdownInline[] {
  const result: MarkdownInline[] = [];
  let i = 0;
  let plainStart = -1;

  // Cached next-delimiter indices prevent O(n^2) rescans on malformed inputs (e.g. repeated `[` or `` ` ``).
  let nextBacktick = -2;
  let nextBold = -2;
  let nextItalic = -2;
  let nextCloseBracket = -2;
  const matchingParens = input.includes("[") && input.includes("(") ? buildMatchingParens(input) : null;

  const flushPlain = (endIdx: number) => {
    if (plainStart >= 0 && endIdx > plainStart) {
      result.push({ kind: "text", text: input.slice(plainStart, endIdx) });
    }
    plainStart = -1;
  };

  while (i < input.length) {
    const ch = input[i]!;

    // Inline code: `...`
    if (ch === "`") {
      if (nextBacktick !== -1 && nextBacktick <= i) {
        nextBacktick = input.indexOf("`", i + 1);
      }
      if (nextBacktick > i + 1) {
        flushPlain(i);
        result.push({ kind: "code", text: input.slice(i + 1, nextBacktick) });
        i = nextBacktick + 1;
        continue;
      }
    }

    // Bold: **...**
    if (ch === "*" && input[i + 1] === "*") {
      if (nextBold !== -1 && nextBold <= i + 1) {
        nextBold = input.indexOf("**", i + 2);
      }
      if (nextBold > i + 2) {
        flushPlain(i);
        result.push({ kind: "bold", text: input.slice(i + 2, nextBold) });
        i = nextBold + 2;
        continue;
      }
    }

    // Italic: *...*
    if (ch === "*" && input[i + 1] !== "*" && input[i + 1] !== " ") {
      if (nextItalic !== -1 && nextItalic <= i) {
        nextItalic = input.indexOf("*", i + 1);
      }
      if (nextItalic > i + 1 && input[nextItalic - 1] !== " ") {
        flushPlain(i);
        result.push({ kind: "italic", text: input.slice(i + 1, nextItalic) });
        i = nextItalic + 1;
        continue;
      }
    }

    // Link: [label](href) — only slice href after confirming label is non-empty so each char is sliced at most once.
    if (ch === "[" && matchingParens !== null) {
      if (nextCloseBracket !== -1 && nextCloseBracket <= i) {
        nextCloseBracket = input.indexOf("]", i + 1);
      }
      const closeBracket = nextCloseBracket;
      if (closeBracket > i + 1 && input[closeBracket + 1] === "(") {
        const openParen = closeBracket + 1;
        const closeParen = matchingParens[openParen]!;
        if (closeParen > openParen + 1) {
          const label = input.slice(i + 1, closeBracket).trim();
          if (label.length > 0) {
            const href = input.slice(openParen + 1, closeParen).trim();
            flushPlain(i);
            if (isSafeExternalHref(href)) {
              result.push({ kind: "link", label, href });
            } else {
              result.push({ kind: "text", text: label });
            }
            i = closeParen + 1;
            continue;
          }
        }
      }
    }

    if (plainStart < 0) {
      plainStart = i;
    }
    i += 1;
  }

  flushPlain(input.length);
  return result;
}

const HEADING_RE = /^(#{1,6})\s+(.*)$/;
const DIVIDER_RE = /^(?:---+|\*\*\*+|___+)\s*$/;
const UNORDERED_ITEM_RE = /^(?:[-*•])\s+(.*)$/;
const ORDERED_ITEM_RE = /^\d+[.)]\s+(.*)$/;
const CJK_CHAR_RE = /[\u3000-\u303F\u3040-\u30FF\u3400-\u4DBF\u4E00-\u9FFF\uF900-\uFAFF\uFF00-\uFFEF]/;
const CJK_OPEN_PUNCT_RE = /[（【《「『〈〔“‘]/;
const CJK_CLOSE_PUNCT_RE = /[）】》」』〉〕，。、；：！？’”]/;

function leadingSpaceCount(line: string): number {
  let count = 0;
  while (count < line.length && (line[count] === " " || line[count] === "\t")) {
    count += line[count] === "\t" ? 2 : 1;
  }
  return count;
}

function isBlockBoundary(trimmed: string): boolean {
  return trimmed.length === 0
    || DIVIDER_RE.test(trimmed)
    || HEADING_RE.test(trimmed)
    || trimmed.startsWith(">")
    || UNORDERED_ITEM_RE.test(trimmed)
    || ORDERED_ITEM_RE.test(trimmed);
}

/** Joins hard-wrapped Markdown continuation lines without inserting spurious spaces between CJK characters. */
function joinWrappedLines(lines: readonly string[]): string {
  if (lines.length === 0) return "";
  if (lines.length === 1) return lines[0]!;
  const parts: string[] = [lines[0]!];
  let prev = lines[0]!;
  for (let i = 1; i < lines.length; i += 1) {
    const next = lines[i]!;
    if (!next) continue;
    if (prev.length > 0) {
      const prevLast = prev[prev.length - 1]!;
      const nextFirst = next[0]!;
      const omitSpace = (CJK_CHAR_RE.test(prevLast) && CJK_CHAR_RE.test(nextFirst))
        || CJK_OPEN_PUNCT_RE.test(prevLast)
        || CJK_CLOSE_PUNCT_RE.test(nextFirst);
      if (!omitSpace) {
        parts.push(" ");
      }
    }
    parts.push(next);
    prev = next;
  }
  return parts.join("");
}

/** Parses Markdown text into structured safe blocks for native NSH rendering. */
export function parseMarkdownBlocks(source: string): MarkdownBlock[] {
  const lines = source.replace(/\r\n?/g, "\n").split("\n");
  const blocks: MarkdownBlock[] = [];
  let idx = 0;

  while (idx < lines.length) {
    const line = lines[idx]!;
    const trimmed = line.trim();

    if (trimmed.length === 0) {
      idx += 1;
      continue;
    }

    if (DIVIDER_RE.test(trimmed)) {
      blocks.push({ kind: "divider" });
      idx += 1;
      continue;
    }

    const heading = HEADING_RE.exec(trimmed);
    if (heading) {
      const level = Math.min(3, Math.max(1, heading[1]!.length)) as 1 | 2 | 3;
      blocks.push({ kind: "heading", level, inlines: parseInlineMarkdown(heading[2]!.trim()) });
      idx += 1;
      continue;
    }

    if (trimmed.startsWith(">")) {
      const quoteLines: string[] = [];
      while (idx < lines.length) {
        const cur = lines[idx]!.trim();
        if (!cur.startsWith(">")) break;
        quoteLines.push(cur.replace(/^>\s?/, ""));
        idx += 1;
      }
      blocks.push({ kind: "blockquote", inlines: parseInlineMarkdown(joinWrappedLines(quoteLines)) });
      continue;
    }

    if (UNORDERED_ITEM_RE.test(trimmed)) {
      const items: MarkdownInline[][] = [];
      while (idx < lines.length) {
        const rawItem = lines[idx]!;
        const match = UNORDERED_ITEM_RE.exec(rawItem.trim());
        if (!match) break;
        const baseIndent = leadingSpaceCount(rawItem);
        const itemLines: string[] = [match[1]!.trim()];
        idx += 1;
        while (idx < lines.length) {
          const rawCont = lines[idx]!;
          const cont = rawCont.trim();
          if (cont.length === 0) break;
          if (leadingSpaceCount(rawCont) <= baseIndent && isBlockBoundary(cont)) break;
          itemLines.push(cont);
          idx += 1;
        }
        items.push(parseInlineMarkdown(joinWrappedLines(itemLines)));
      }
      blocks.push({ kind: "list", ordered: false, items });
      continue;
    }

    if (ORDERED_ITEM_RE.test(trimmed)) {
      const items: MarkdownInline[][] = [];
      while (idx < lines.length) {
        const rawItem = lines[idx]!;
        const match = ORDERED_ITEM_RE.exec(rawItem.trim());
        if (!match) break;
        const baseIndent = leadingSpaceCount(rawItem);
        const itemLines: string[] = [match[1]!.trim()];
        idx += 1;
        while (idx < lines.length) {
          const rawCont = lines[idx]!;
          const cont = rawCont.trim();
          if (cont.length === 0) break;
          if (leadingSpaceCount(rawCont) <= baseIndent && isBlockBoundary(cont)) break;
          itemLines.push(cont);
          idx += 1;
        }
        items.push(parseInlineMarkdown(joinWrappedLines(itemLines)));
      }
      blocks.push({ kind: "list", ordered: true, items });
      continue;
    }

    const paraLines: string[] = [];
    while (idx < lines.length) {
      const cur = lines[idx]!.trim();
      if (isBlockBoundary(cur)) {
        break;
      }
      paraLines.push(cur);
      idx += 1;
    }
    blocks.push({ kind: "paragraph", inlines: parseInlineMarkdown(joinWrappedLines(paraLines)) });
  }

  return blocks;
}

function renderInline(inline: MarkdownInline): JSX.Element {
  switch (inline.kind) {
    case "text":
      return <Text>{inline.text}</Text>;
    case "bold":
      return <Text class="font-semibold text-foreground">{inline.text}</Text>;
    case "italic":
      return <Text class="italic">{inline.text}</Text>;
    case "code":
      return <Text class="rounded-sm bg-muted px-1 font-mono text-(length:--type-xs) text-foreground">{inline.text}</Text>;
    case "link":
      return (
        <Link
          href={inline.href}
          openWith="system"
          hitSlop={6}
          accessibilityLabel={inline.label}
          class={`${focusRing} cursor-pointer text-ring hover:opacity-85 active:opacity-75`}
        >
          <Text class="underline">{inline.label}</Text>
        </Link>
      );
  }
}

function InlineRun(props: { inlines: readonly MarkdownInline[]; class?: string; role?: "header" }) {
  return (
    <Text
      role={props.role}
      style={{ userSelect: "text" }}
      class={`leading-relaxed text-foreground ${props.class ?? ""}`}
    >
      <Each of={props.inlines}>
        {(span) => <Text>{renderInline(span())}</Text>}
      </Each>
    </Text>
  );
}

/** Renders a safe, theme-tokenized subset of Markdown using native NSH text and links. */
export function MarkdownText(props: MarkdownTextProps) {
  const blocks = () => parseMarkdownBlocks(props.content);
  return (
    <View class={`min-w-0 gap-3 ${props.class ?? ""}`}>
      <Each of={blocks()}>
        {(block) => {
          const current = block();
          switch (current.kind) {
            case "divider":
              return <View class="my-1 h-px bg-border" />;
            case "heading": {
              const sizeClass = current.level === 1
                ? "text-(length:--type-base) font-semibold pt-1"
                : current.level === 2
                  ? "text-(length:--type-sm) font-semibold pt-1"
                  : "text-(length:--type-sm) font-semibold text-muted-foreground";
              return <InlineRun role="header" inlines={current.inlines} class={sizeClass} />;
            }
            case "blockquote":
              return (
                <View class="rounded-r-md border-l-2 border-primary/50 bg-muted/50 px-3 py-2">
                  <InlineRun inlines={current.inlines} class="text-(length:--type-sm) text-muted-foreground" />
                </View>
              );
            case "list":
              return (
                <View class="min-w-0 gap-1.5 pl-1">
                  <Each of={current.items}>
                    {(item, idx) => (
                      <View class="min-w-0 flex-row items-start gap-2">
                        <Text class="shrink-0 pt-0.5 text-(length:--type-xs) font-semibold tabular-nums text-muted-foreground">
                          {current.ordered ? `${idx() + 1}.` : "•"}
                        </Text>
                        <View class="min-w-0 flex-1">
                          <InlineRun inlines={item()} class="text-(length:--type-sm)" />
                        </View>
                      </View>
                    )}
                  </Each>
                </View>
              );
            case "paragraph":
              return <InlineRun inlines={current.inlines} class="text-(length:--type-sm)" />;
          }
        }}
      </Each>
    </View>
  );
}
