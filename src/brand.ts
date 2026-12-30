import manifest from "../nsh.json";

export const ORG_NAME = "DangoVR";
export const APP_NAME = manifest.name;
export const APP_ID = manifest.id;
export const APP_VERSION = manifest.version;

export function displayVersion(version: string, commitSha?: string | null): string {
  if (!/^\d+\.\d+\.\d+-main\.\d+$/.test(version)) return version;
  return commitSha && /^[a-f0-9]{8,40}$/i.test(commitSha) ? `main#${commitSha.slice(0, 8).toLowerCase()}` : "main";
}

export const HOMEPAGE_URL = "https://dangovr.dev";
export const REPO_URL = "https://github.com/DangoVR/DangoFBT";
export const RELEASES_URL = `${REPO_URL}/releases`;
export const TRACKER_FIRMWARE_URL = "https://github.com/jitingcn/SlimeVR-Tracker-nRF";
export const RECEIVER_FIRMWARE_URL = "https://github.com/jitingcn/SlimeVR-Tracker-nRF-Receiver";
export const FIRMWARE_RELEASES_URL = `${TRACKER_FIRMWARE_URL}/releases`;
export const ISSUES_URL = "https://github.com/DangoVR/DangoFBT/issues";

export const DOCS_BASE_URL = "https://docs.dangovr.dev";
export const DOCS_LINKS = {
  home: `${DOCS_BASE_URL}/`,
  oscTracking: `${DOCS_BASE_URL}/server/osc-information.html`,
  networkProfilePublic: `${DOCS_BASE_URL}/common-issues.html#network-profile-is-currently-set-to-public`,
  vrchatConfig: `${DOCS_BASE_URL}/tools/vrchat-config.html`,
} as const;

export const COMMUNITY_URL = ISSUES_URL;
