import activateSlimeNrfDevTools, {
  PLUGIN_ID as SLIMENRF_DEVTOOLS_PLUGIN_ID,
} from "../../extensions/slimenrf-devtools/index";
import activateSlimeNrfManager, {
  PLUGIN_ID as SLIMENRF_MANAGER_PLUGIN_ID,
} from "../../extensions/slimenrf-manager/index";
import { registerBuiltinOfficialExtension } from "./plugins";

/**
 * Registers the built-in official first-party extensions (`dev.dangovr.slimenrf`
 * and `dev.dangovr.slimenrf.devtools`) as Tier A fallbacks that activate when no
 * external signed `.nshpkg` with the same id is installed and yield seamlessly
 * when one is hot-installed. Safe to call repeatedly.
 */
export function registerBuiltinOfficialExtensions(): void {
  registerBuiltinOfficialExtension({
    id: SLIMENRF_MANAGER_PLUGIN_ID,
    activate: activateSlimeNrfManager,
  });
  registerBuiltinOfficialExtension({
    id: SLIMENRF_DEVTOOLS_PLUGIN_ID,
    activate: activateSlimeNrfDevTools,
  });
}

export {
  activateSlimeNrfDevTools,
  activateSlimeNrfManager,
  SLIMENRF_DEVTOOLS_PLUGIN_ID,
  SLIMENRF_MANAGER_PLUGIN_ID,
};
