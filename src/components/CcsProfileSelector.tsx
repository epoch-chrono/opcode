import React, { useEffect, useState } from "react";
import { Check, Layers } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Popover } from "@/components/ui/popover";
import { api, type CcsProfile } from "@/lib/api";
import { getEnvironmentInfo } from "@/lib/apiAdapter";
import { cn } from "@/lib/utils";

interface CcsProfileSelectorProps {
  /**
   * Called after the profile changed, so the caller can refresh every view that
   * reads from the configuration directory.
   */
  onProfileChanged?: () => void;
  className?: string;
}

/**
 * Selects which CCS account profile the app reads from and spawns against.
 *
 * Renders nothing when ccs is not on PATH, which keeps the app identical to what
 * it was for anyone not using CCS.
 */
export const CcsProfileSelector: React.FC<CcsProfileSelectorProps> = ({
  onProfileChanged,
  className,
}) => {
  const [available, setAvailable] = useState(false);
  const [profiles, setProfiles] = useState<CcsProfile[]>([]);
  const [active, setActive] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [open, setOpen] = useState(false);

  useEffect(() => {
    void load();
  }, []);

  const load = async () => {
    // Desktop only, checked before any call. In web mode these commands are not
    // registered, so the request would 404 into the catch below and hide the
    // selector anyway — but relying on a failed round-trip to enforce a security
    // boundary is not the same as enforcing it. Whoever starts the web server
    // fixes the identity it runs under; see ADR-0004.
    if (!getEnvironmentInfo().isTauri) return;

    const isAvailable = await api.ccsIsAvailable();
    setAvailable(isAvailable);
    if (!isAvailable) return;
    try {
      const [list, current] = await Promise.all([
        api.ccsListProfiles(),
        api.ccsGetActiveProfile(),
      ]);
      setProfiles(list);
      setActive(current);
    } catch (err) {
      console.error("Failed to load CCS profiles:", err);
    }
  };

  const select = async (name: string | null) => {
    if (busy || name === active) return;
    setBusy(true);
    setError(null);
    try {
      await api.ccsSetActiveProfile(name);
      setActive(name);
      setOpen(false);
      onProfileChanged?.();
    } catch (err) {
      // The backend refuses while a session is running; show why rather than
      // failing silently.
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  if (!available) return null;

  // A stored profile that ccs no longer reports still shows, marked, rather than
  // being dropped: a PATH problem should not look like the selection was lost.
  const missing = active !== null && !profiles.some((p) => p.name === active);

  const trigger = (
    <Button variant="ghost" size="sm" className="h-auto py-1 px-2 hover:bg-accent">
      <div className="flex items-center space-x-2 text-xs">
        <Layers className="h-3 w-3 text-muted-foreground" />
        <span>{active ?? "Default"}</span>
        {missing && <span className="text-destructive">(unavailable)</span>}
      </div>
    </Button>
  );

  const row = (name: string | null, label: string, subtitle?: string) => (
    <button
      key={label}
      type="button"
      disabled={busy}
      onClick={() => void select(name)}
      className={cn(
        "flex w-full items-start justify-between rounded px-2 py-1.5 text-left text-xs",
        "hover:bg-accent disabled:opacity-50"
      )}
    >
      <span className="flex flex-col">
        <span>{label}</span>
        {subtitle && <span className="text-muted-foreground">{subtitle}</span>}
      </span>
      {active === name && <Check className="h-3 w-3 shrink-0" />}
    </button>
  );

  return (
    <div className={className}>
      <Popover
        open={open}
        onOpenChange={setOpen}
        trigger={trigger}
        content={
          <div className="w-72 space-y-1">
            <p className="px-2 pb-1 text-xs font-medium text-muted-foreground">
              Claude profile
            </p>
            {row(null, "Default", "~/.claude")}
            {profiles.map((p) => row(p.name, p.name, p.instance_path))}
            {missing && (
              <p className="px-2 pt-1 text-xs text-destructive">
                {active} is no longer reported by ccs; using the default.
              </p>
            )}
            {error && <p className="px-2 pt-1 text-xs text-destructive">{error}</p>}
          </div>
        }
      />
    </div>
  );
};
