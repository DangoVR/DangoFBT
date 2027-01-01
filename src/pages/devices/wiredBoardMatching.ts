import type { FirmwareCandidateSnapshot, RemoteFirmwareArtifact } from "../../store/deviceManagement";
import type { PreDfuDeviceMemory } from "./workspaceState";

export const PRE_DFU_MEMORY_TTL_MS = 90_000;

export interface WiredArtifactOption {
  readonly artifact: RemoteFirmwareArtifact;
  readonly variantLabel: string;
  readonly matchedTarget: string | null;
}

export type WiredArtifactMatchResult =
  | {
      readonly kind: "unique";
      readonly option: WiredArtifactOption;
      readonly alternatives: readonly WiredArtifactOption[];
      readonly fromPreDfuMemory: boolean;
      readonly memoryDeviceLabel?: string;
    }
  | {
      readonly kind: "variants";
      readonly boardFamily: string;
      readonly options: readonly WiredArtifactOption[];
    }
  | { readonly kind: "unknown" };

/** Single-target UF2 / OpenDFU bootloader board IDs mapped to exact catalog targets or filename keys. */
const SINGLE_BOARD_TARGETS: Readonly<Record<string, { readonly targets: readonly string[]; readonly nameHints: readonly string[]; readonly ext: "uf2" | "hex" }>> = {
  "holyiot-21017": { targets: ["holyiot-21017"], nameHints: ["holyiot"], ext: "hex" },
  "nordic-dongle-receiver": { targets: ["nrf52840dongle/nrf52840"], nameHints: ["nordic_ebyte", "nrf52840dongle"], ext: "hex" },
  "mochi": { targets: ["mochi_uf2/nrf52833"], nameHints: ["mochi_tracker"], ext: "uf2" },
  "nrf52833-spiro-miro": { targets: ["miro_uf2/nrf52833"], nameHints: ["miro_tracker"], ext: "uf2" },
  "nrf52840-sk-cheesecake-p00": { targets: ["sk_cheesecake_nrf_p00/nrf52840/uf2"], nameHints: ["cheesecake_p00"], ext: "uf2" },
  "nrf52840-sk-cheesecake-p10": { targets: ["sk_cheesecake_nrf_p10/nrf52840/uf2"], nameHints: ["cheesecake_p10"], ext: "uf2" },
  "nrf52833-sorakage-cheesecake-r33": { targets: ["sk_cheesecake_recv33/nrf52833/uf2"], nameHints: ["cheesecake_recv33"], ext: "uf2" },
  "kawazu": { targets: ["kawazu_uf2/nrf52833"], nameHints: ["kawazu_tracker"], ext: "uf2" },
  "kawazu-tracker": { targets: ["kawazu_uf2/nrf52833"], nameHints: ["kawazu_tracker"], ext: "uf2" },
  "nrf52840-slimenrfreceiver-eteedongle": { targets: ["etee_dongle_uf2/nrf52840"], nameHints: ["etee_receiver"], ext: "uf2" },
  "etee-dongle-receiver": { targets: ["etee_dongle_uf2/nrf52840"], nameHints: ["etee_receiver"], ext: "uf2" },
  "nrf52840-seeedxiaosense-v1": { targets: ["xiao_ble/nrf52840/sense"], nameHints: ["xiao_sense_tracker"], ext: "uf2" },
  "nekonya-receiver": { targets: ["nekonya_uf2/nrf52833"], nameHints: ["nekonya_receiver"], ext: "uf2" },
  "nekonya-tracker": { targets: ["nekonya_tracker_uf2/nrf52833"], nameHints: ["nekonya_tracker"], ext: "uf2" },
  "dawn-tracker-mini": { targets: ["dawn_tracker_mini_uf2/nrf52833"], nameHints: ["dawn_tracker_mini"], ext: "uf2" },
  "nini-mag-tracker": { targets: ["nini_slimevr_mag_uf2/nrf52833"], nameHints: ["nini_slimevr_mag"], ext: "uf2" },
  "slimevr-receiver-p1": { targets: ["dangofbt_butterfly_p1/nrf52833/uf2"], nameHints: ["butterfly_p1"], ext: "uf2" },
  "slimevr-styria-mini": { targets: ["styria_mini_uf2/nrf52840/spi"], nameHints: ["styria_mini"], ext: "uf2" },
  "slimevr-styria-receiver-r1": { targets: ["styria_r1_uf2/nrf52840"], nameHints: ["styria_r1_receiver"], ext: "uf2" },
  "slimevr-aerorx-receiver-r1": { targets: ["aerorx_r1_uf2/nrf52840"], nameHints: ["aerorx_r1_receiver"], ext: "uf2" },
  "foxsnacklite-v2": { targets: ["foxsnacklite_uf2/nrf52840"], nameHints: ["foxsnacklite_tracker"], ext: "uf2" },
  "foxsnack-v3": { targets: ["foxsnacklitev3_uf2/nrf52840"], nameHints: ["foxsnacklitev3_tracker"], ext: "uf2" },
  "foxdobgle33-v1": { targets: ["foxdongle33_uf2/nrf52833"], nameHints: ["foxdongle33_receiver"], ext: "uf2" },
  "foxdongleneo-v1": { targets: ["foxdongleneo_uf2/nrf52840"], nameHints: ["foxdongleneo_receiver"], ext: "uf2" },
  "slimevr-tracker-aerotracker": { targets: ["aero_tracker_uf2/nrf52840"], nameHints: ["aero_tracker.uf2"], ext: "uf2" },
  "slimevr-tracker-aerotracker-pro": { targets: ["aero_pro_uf2/nrf52840"], nameHints: ["aero_tracker_pro"], ext: "uf2" },
  "slimevr-tracker-aerotracker-ultra": { targets: ["aero_ultra_uf2/nrf52840"], nameHints: ["aero_tracker_ultra"], ext: "uf2" },
};

/** 1-to-many UF2 bootloader board families where INFO_UF2.TXT alone cannot disambiguate variants. */
interface MultiVariantFamily {
  readonly familyKey: string;
  readonly boardIds: readonly string[];
  readonly targetPrefixes: readonly string[];
  readonly excludeTargetSubstrings?: readonly string[];
  readonly filenamePattern: RegExp;
  readonly excludeFilenamePattern?: RegExp;
}

const MULTI_VARIANT_FAMILIES: readonly MultiVariantFamily[] = [
  {
    familyKey: "promicro",
    boardIds: ["nrf52840-slimenrftracker-promicro"],
    targetPrefixes: ["promicro_uf2/", "dangofbt_promicro", "dangofbt_chrysalis"],
    filenamePattern: /promicro|chrysalis/i,
  },
  {
    familyKey: "xiao",
    boardIds: ["nrf52840-seeedxiao-v1"],
    targetPrefixes: ["xiao_ble/nrf52840", "dangofbt_xiao_ble"],
    excludeTargetSubstrings: ["/sense", "_sense"],
    filenamePattern: /xiao/i,
    excludeFilenamePattern: /sense/i,
  },
];

function normalized(raw: string | null | undefined): string {
  return (raw ?? "").trim().toLowerCase();
}

function isEligibleArtifact(item: RemoteFirmwareArtifact, expectedExt: "uf2" | "hex"): boolean {
  if (item.kind !== "application") return false;
  const lower = item.name.toLowerCase();
  if (lower.endsWith(".uf2") || lower.endsWith(".hex") || lower.endsWith(".bin")) {
    return lower.endsWith(`.${expectedExt}`);
  }
  // CI runs (trackerCi / receiverCi) return extensionless or .zip artifact names.
  if (expectedExt === "hex") {
    const targets = (item.matchedBoardTargets ?? []).map((target) => target.toLowerCase());
    return targets.some((target) => target.includes("holyiot") || target.includes("nrf52840dongle") || target.includes("nrf52840dk"))
      || /holyiot|nordic|ebyte|nrf52840dongle|nrf52840dk/i.test(lower);
  }
  return !/holyiot|nrf52840dongle|nrf52840dk|esp32|esp8266/i.test(lower);
}

function isDataCollectArtifact(name: string): boolean {
  return /datacollect/i.test(name);
}

/** Infers the multi-variant family key from a runtime boardTarget or bootloader Board-ID. */
export function inferBoardFamilyFromTarget(boardTargetOrId: string | null | undefined): string | null {
  const key = normalized(boardTargetOrId);
  if (!key) return null;
  for (const family of MULTI_VARIANT_FAMILIES) {
    if (family.boardIds.includes(key)) return family.familyKey;
    if (
      family.targetPrefixes.some((prefix) => key.startsWith(prefix))
      && !family.excludeTargetSubstrings?.some((bad) => key.includes(bad))
    ) {
      return family.familyKey;
    }
  }
  return null;
}

/** Produces a concise human-readable variant summary (e.g. "Tracker · StackedSmol SPI" or "Receiver"). */
export function wiredVariantSummary(artifact: RemoteFirmwareArtifact): string {
  const name = artifact.name.replace(/\.(uf2|hex|bin|zip)$/i, "");
  const lower = name.toLowerCase();
  const isReceiver = lower.includes("receiver");
  const role = isReceiver ? "Receiver" : lower.includes("tracker") ? "Tracker" : "";
  const qualifiers: string[] = [];
  if (lower.includes("stackedsmol")) qualifiers.push("StackedSmol");
  if (lower.includes("chrysalis")) qualifiers.push("Chrysalis");
  if (lower.includes("lwkj_icm45v1")) qualifiers.push("LWKJ ICM45V1");
  if (lower.includes("smspi")) qualifiers.push("SMSPI");
  if (lower.includes("601n1")) qualifiers.push("601N1");
  if (lower.includes("new_tracker") || lower.includes("new wiring")) qualifiers.push("New wiring");
  else if (lower.includes("xiao") && !lower.includes("sense") && lower.includes("tracker")) qualifiers.push("Original wiring");
  if (!lower.includes("smspi") && (lower.includes("_spi") || lower.endsWith("spi"))) qualifiers.push("SPI");
  if (lower.includes("_i2c") || lower.endsWith("i2c")) qualifiers.push("I2C");
  if (isDataCollectArtifact(name)) qualifiers.push("DataCollect CDC");
  const parts = [role, qualifiers.join(" ")].filter(Boolean);
  return parts.length > 0 ? parts.join(" · ") : name;
}

function artifactMatchesExactTarget(artifact: RemoteFirmwareArtifact, target: string, role?: "receiver" | "tracker"): boolean {
  const lowerTarget = target.toLowerCase();
  const normalizedTarget = lowerTarget === "xiao_ble/nrf52840-receiver" ? "xiao_ble/nrf52840" : lowerTarget;
  const targets = (artifact.matchedBoardTargets ?? []).map((item) => item.toLowerCase());
  if (targets.length > 0 && (targets.includes(lowerTarget) || targets.includes(normalizedTarget))) {
    if (!role) return true;
    const lowerName = artifact.name.toLowerCase();
    return role === "receiver" ? lowerName.includes("receiver") : !lowerName.includes("receiver");
  }
  return false;
}

function filterPreferredArtifacts(list: readonly RemoteFirmwareArtifact[]): readonly RemoteFirmwareArtifact[] {
  const standard = list.filter((item) => !isDataCollectArtifact(item.name));
  return standard.length > 0 ? standard : list;
}

function toOption(artifact: RemoteFirmwareArtifact, matchedTarget: string | null = null): WiredArtifactOption {
  return {
    artifact,
    variantLabel: wiredVariantSummary(artifact),
    matchedTarget: matchedTarget ?? artifact.matchedBoardTargets?.[0] ?? null,
  };
}

/**
 * Matches online release artifacts against a wired UF2 or OpenDFU candidate.
 * Uses 90-second pre-DFU memory when available to disambiguate 1-to-many UF2 families safely.
 */
export function matchWiredArtifacts(
  candidate: FirmwareCandidateSnapshot,
  artifacts: readonly RemoteFirmwareArtifact[],
  memory: PreDfuDeviceMemory | null,
  nowMs: number = Date.now(),
): WiredArtifactMatchResult {
  if (candidate.kind !== "application") return { kind: "unknown" };
  const expectedExt: "uf2" | "hex" | null =
    candidate.method === "openDfu"
      ? "hex"
      : candidate.method === "uf2Single" || candidate.method === "uf2Batch"
        ? "uf2"
        : null;
  if (!expectedExt) return { kind: "unknown" };

  const eligible = artifacts.filter((item) => isEligibleArtifact(item, expectedExt));
  if (eligible.length === 0) return { kind: "unknown" };

  const boardKey = normalized(candidate.boardId);
  if (!boardKey) return { kind: "unknown" };
  const volumeId = "bootloaderVolume" in candidate.target ? candidate.target.bootloaderVolume.volumeIdentity : null;
  const usableMemory = volumeId && memory?.ignoredVolumeIds?.includes(volumeId) ? null : memory;

  // 1. Check multi-variant UF2 families first (ProMicro, Seeed XIAO)
  const family = MULTI_VARIANT_FAMILIES.find((entry) => entry.boardIds.includes(boardKey));
  if (family) {
    const familyArtifacts = eligible.filter((item) => {
      const targets = (item.matchedBoardTargets ?? []).map((t) => t.toLowerCase());
      const byTarget = targets.some(
        (t) =>
          family.targetPrefixes.some((prefix) => t.startsWith(prefix))
          && !family.excludeTargetSubstrings?.some((bad) => t.includes(bad)),
      );
      if (byTarget) return true;
      return family.filenamePattern.test(item.name) && !family.excludeFilenamePattern?.test(item.name);
    });
    if (familyArtifacts.length === 0) return { kind: "unknown" };

    const allOptions = familyArtifacts.map((item) => toOption(item));

    // Check fresh Pre-DFU memory for exact boardTarget disambiguation
    const freshMemory =
      usableMemory
      && nowMs - usableMemory.recordedAtMs <= PRE_DFU_MEMORY_TTL_MS
      && (usableMemory.boardFamilyHint === family.familyKey || inferBoardFamilyFromTarget(usableMemory.exactBoardTarget) === family.familyKey)
        ? usableMemory
        : null;

    if (freshMemory?.exactBoardTarget) {
      const exactMatches = filterPreferredArtifacts(
        familyArtifacts.filter((item) =>
          artifactMatchesExactTarget(item, freshMemory.exactBoardTarget!, freshMemory.role),
        ),
      );
      if (exactMatches.length === 1) {
        const chosen = toOption(exactMatches[0], freshMemory.exactBoardTarget);
        return {
          kind: "unique",
          option: chosen,
          alternatives: allOptions.filter((opt) => opt.artifact.url !== chosen.artifact.url),
          fromPreDfuMemory: true,
          memoryDeviceLabel: freshMemory.label,
        };
      }
    }

    // Without exact Pre-DFU disambiguation, never guess: present filtered family variants.
    const preferred = filterPreferredArtifacts(familyArtifacts);
    const roleFiltered = freshMemory
      ? preferred.filter((item) => {
          const isReceiver = item.name.toLowerCase().includes("receiver");
          return freshMemory.role === "receiver" ? isReceiver : !isReceiver;
        })
      : preferred;
    const shown = roleFiltered.length > 0 ? roleFiltered : preferred;
    return {
      kind: "variants",
      boardFamily: candidate.boardId ?? family.familyKey,
      options: shown.map((item) => toOption(item)),
    };
  }

  // 2. Check known 1:1 UF2 and OpenDFU boards
  const single = SINGLE_BOARD_TARGETS[boardKey];
  if (single && single.ext === expectedExt) {
    const matched = filterPreferredArtifacts(
      eligible.filter((item) => {
        const targets = (item.matchedBoardTargets ?? []).map((t) => t.toLowerCase());
        if (single.targets.some((t) => targets.includes(t.toLowerCase()))) return true;
        const lowerName = item.name.toLowerCase();
        return single.nameHints.some((hint) => lowerName.includes(hint));
      }),
    );
    if (matched.length === 1) {
      const allMatched = eligible.filter((item) => {
        const targets = (item.matchedBoardTargets ?? []).map((t) => t.toLowerCase());
        if (single.targets.some((t) => targets.includes(t.toLowerCase()))) return true;
        const lowerName = item.name.toLowerCase();
        return single.nameHints.some((hint) => lowerName.includes(hint));
      });
      const chosen = toOption(matched[0], single.targets[0]);
      return {
        kind: "unique",
        option: chosen,
        alternatives: allMatched
          .filter((item) => item.url !== chosen.artifact.url)
          .map((item) => toOption(item, single.targets[0])),
        fromPreDfuMemory: false,
      };
    }
    if (matched.length > 1) {
      return {
        kind: "variants",
        boardFamily: candidate.boardId ?? boardKey,
        options: matched.map((item) => toOption(item, single.targets[0])),
      };
    }
  }

  // 3. Fallback: direct exact boardTarget match on artifact metadata (e.g. direct target name reported)
  const directMatches = filterPreferredArtifacts(
    eligible.filter((item) => artifactMatchesExactTarget(item, boardKey)),
  );
  if (directMatches.length === 1) {
    return {
      kind: "unique",
      option: toOption(directMatches[0], candidate.boardId),
      alternatives: [],
      fromPreDfuMemory: false,
    };
  }
  if (directMatches.length > 1) {
    return {
      kind: "variants",
      boardFamily: candidate.boardId ?? boardKey,
      options: directMatches.map((item) => toOption(item, candidate.boardId)),
    };
  }

  return { kind: "unknown" };
}
