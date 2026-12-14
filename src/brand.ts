import manifest from "../nsh.json";

export const ORG_NAME = "DangoVR";
export const APP_NAME = manifest.name;
export const APP_ID = manifest.id;
export const APP_VERSION = manifest.version;

export const HOMEPAGE_URL = "https://dangovr.dev";
export const REPO_URL = "https://github.com/DangoVR/DangoFBT";
export const ISSUES_URL = "https://github.com/DangoVR/DangoFBT/issues";

/** Upstream SlimeVR compatibility technical reference docs (factual reference). */
export const DOCS_BASE_URL = "https://docs.slimevr.dev";
export const DOCS_LINKS = {
  home: `${HOMEPAGE_URL}/`,
  oscTracking: `${DOCS_BASE_URL}/server/osc-information.html`,
  networkProfilePublic: `${DOCS_BASE_URL}/common-issues.html#network-profile-is-currently-set-to-public`,
  vrchatConfig: `${DOCS_BASE_URL}/tools/vrchat-config.html`,
} as const;

export const COMMUNITY_URL = ISSUES_URL;
