import manifest from "../nsh.json";

export const APP_NAME = manifest.name;
export const APP_ID = manifest.id;
export const APP_VERSION = manifest.version;

export const DOCS_BASE_URL = "https://docs.slimevr.dev";
export const DOCS_LINKS = {
  home: `${DOCS_BASE_URL}/`,
  oscTracking: `${DOCS_BASE_URL}/server/osc-information.html`,
  networkProfilePublic: `${DOCS_BASE_URL}/common-issues.html#network-profile-is-currently-set-to-public`,
  vrchatConfig: `${DOCS_BASE_URL}/tools/vrchat-config.html`,
} as const;

export const COMMUNITY_URL = "https://discord.gg/slimevr";
