/**
 * The local path of a file dropped on the window, from the `file:` URL NSH
 * gives; `null` for anything else (a web link, a malformed URL).
 */
export function droppedFilePath(uri: string): string | null {
  if (!uri.toLowerCase().startsWith("file:")) return null;
  let parsed: URL;
  let path: string;
  try {
    parsed = new URL(uri);
    path = decodeURIComponent(parsed.pathname);
  } catch {
    return null;
  }
  const host = parsed.hostname;
  if (host && host.toLowerCase() !== "localhost") {
    // Preserve UNC server name for network shares (`file://server/share/file` -> `//server/share/file`).
    return `//${host}${path}`;
  }
  // `file:///C:/dir/name` reads as `/C:/dir/name`: that first slash is not part of a Windows path.
  return /^\/[A-Za-z]:\//.test(path) ? path.slice(1) : path;
}
