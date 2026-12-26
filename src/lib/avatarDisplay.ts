export const MAX_GAME_AVATAR_NAME_CHARS = 64;

/**
 * Masks the middle characters of an avatar ID (preserving `avtr_` prefix and short
 * leading/trailing anchors so avatars stay distinguishable without exposing full IDs).
 */
export function maskAvatarId(id: string): string {
  const hasPrefix = id.length >= 5 && id.slice(0, 5).toLowerCase() === "avtr_";
  const prefix = hasPrefix ? id.slice(0, 5) : "";
  const body = hasPrefix ? id.slice(5) : id;
  if (body.length >= 9) {
    return `${prefix}${body.slice(0, 4)}****${body.slice(-4)}`;
  }
  if (body.length >= 5) {
    return `${prefix}${body.slice(0, 2)}****${body.slice(-2)}`;
  }
  if (body.length >= 3) {
    return `${prefix}${body.slice(0, 1)}****${body.slice(-1)}`;
  }
  return id;
}

/** Formats an avatar ID with an optional user remark and default middle-masking. */
export function formatAvatarDisplay(
  id: string,
  remark?: string | null,
  revealId = false,
): string {
  const shownId = revealId ? id : maskAvatarId(id);
  const trimmed = remark?.trim();
  return trimmed ? `${trimmed} (${shownId})` : shownId;
}
