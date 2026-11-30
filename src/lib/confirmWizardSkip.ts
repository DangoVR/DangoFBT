import type { EngineStore } from "../store";
import { AlertDialog } from "../ui";

export async function confirmWizardSkip(store: Pick<EngineStore, "t" | "tRich">): Promise<boolean> {
  const choice = await AlertDialog.show({
    title: store.t("onboarding-skip"),
    description: store.tRich("onboarding-setup_warning").map((span) => "text" in span ? span.text : span.label).join(""),
    actions: [
      { id: "cancel", label: store.t("onboarding-setup_warning-cancel"), role: "cancel" },
      { id: "skip", label: store.t("onboarding-setup_warning-skip"), role: "destructive" },
    ],
    closeOnEscape: true,
  });
  return choice.action === "skip";
}
