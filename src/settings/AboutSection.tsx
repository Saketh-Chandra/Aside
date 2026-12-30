import { useEffect, useRef, useState } from "react";
import { HugeiconsIcon } from "@hugeicons/react";
import {
  ArrowUpRight01Icon,
  BookOpen01Icon,
  Bug01Icon,
  CheckmarkCircle02Icon,
  Copy01Icon,
  GithubIcon,
  LicenseIcon,
  Shield01Icon,
} from "@hugeicons/core-free-icons";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { SettingsCard, SettingsRow } from "@/components/ui/settings-primitives";
import asideLogo from "@/assets/aside-logo.png";
import { openAboutLink, type AboutLinkKind } from "./ipc";
import { messageOf } from "./errors";

type Props = {
  appVersion: string;
  onNotice: (message: string | null) => void;
  onError: (message: string | null) => void;
};

export function AboutSection({ appVersion, onNotice, onError }: Props) {
  const [copied, setCopied] = useState(false);
  const copiedTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (copiedTimerRef.current !== null) {
        window.clearTimeout(copiedTimerRef.current);
      }
    };
  }, []);

  async function onOpen(kind: AboutLinkKind) {
    onError(null);
    try {
      await openAboutLink(kind);
    } catch (openError) {
      onError(messageOf(openError));
    }
  }

  async function onCopyVersion() {
    onError(null);
    const label = appVersion ? `Aside v${appVersion}` : "Aside";
    try {
      await navigator.clipboard.writeText(label);
      setCopied(true);
      onNotice(`Copied "${label}".`);
      if (copiedTimerRef.current !== null) {
        window.clearTimeout(copiedTimerRef.current);
      }
      copiedTimerRef.current = window.setTimeout(() => setCopied(false), 1800);
    } catch (copyError) {
      onError(messageOf(copyError));
    }
  }

  return (
    <div className="space-y-4">
      <SettingsCard>
        <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-4">
          <div className="flex min-w-0 items-center gap-3.5">
            <img
              src={asideLogo}
              alt="Aside"
              draggable={false}
              className="size-12 shrink-0 select-none [filter:drop-shadow(0_1.5px_2.5px_rgba(0,0,0,0.12))] dark:[filter:drop-shadow(0_0_0.8px_rgba(255,255,255,0.35))_drop-shadow(0_3px_8px_rgba(0,0,0,0.5))]"
            />
            <div className="min-w-0 space-y-1">
              <div className="flex flex-wrap items-center gap-2">
                <h2 className="text-[1rem] leading-5 font-semibold tracking-[-0.015em] text-foreground">
                  Aside
                </h2>
                {appVersion ? (
                  <Badge variant="neutral" className="tabular-nums">
                    v{appVersion}
                  </Badge>
                ) : null}
              </div>
              <p className="max-w-md text-xs leading-4 text-muted-foreground">
                A 3D character steps onto your screen to remind you to drink water, stand up,
                and walk away from your desk. Then it leaves.
              </p>
            </div>
          </div>
          <Button size="xs" variant="outline" onClick={() => void onCopyVersion()}>
            <HugeiconsIcon
              icon={copied ? CheckmarkCircle02Icon : Copy01Icon}
              className="size-3.5"
              strokeWidth={1.8}
            />
            {copied ? "Copied" : "Copy version"}
          </Button>
        </div>
      </SettingsCard>

      <SettingsCard title="Project">
        <SettingsRow
          title="Release notes"
          description="What changed in this version on GitHub Releases."
          control={
            <Button
              size="xs"
              variant="outline"
              onClick={() => void onOpen("release_notes")}
            >
              <HugeiconsIcon icon={BookOpen01Icon} className="size-3.5" strokeWidth={1.8} />
              Open notes
              <HugeiconsIcon icon={ArrowUpRight01Icon} className="size-3" strokeWidth={1.8} />
            </Button>
          }
        />
        <SettingsRow
          title="Source code"
          description="github.com/Saketh-Chandra/Aside"
          control={
            <Button
              size="xs"
              variant="outline"
              onClick={() => void onOpen("repository")}
            >
              <HugeiconsIcon icon={GithubIcon} className="size-3.5" strokeWidth={1.8} />
              Open GitHub
              <HugeiconsIcon icon={ArrowUpRight01Icon} className="size-3" strokeWidth={1.8} />
            </Button>
          }
        />
        <SettingsRow
          title="Report an issue"
          description="Found a bug or have an idea? Open an issue on GitHub."
          control={
            <Button size="xs" variant="outline" onClick={() => void onOpen("issues")}>
              <HugeiconsIcon icon={Bug01Icon} className="size-3.5" strokeWidth={1.8} />
              New issue
              <HugeiconsIcon icon={ArrowUpRight01Icon} className="size-3" strokeWidth={1.8} />
            </Button>
          }
        />
        <SettingsRow
          title="Security"
          description="Report vulnerabilities privately through GitHub Security Advisories."
          control={
            <Button size="xs" variant="outline" onClick={() => void onOpen("security")}>
              <HugeiconsIcon icon={Shield01Icon} className="size-3.5" strokeWidth={1.8} />
              Report
              <HugeiconsIcon icon={ArrowUpRight01Icon} className="size-3" strokeWidth={1.8} />
            </Button>
          }
        />
      </SettingsCard>

      <SettingsCard title="License & credits">
        <SettingsRow
          title="License"
          description="BSD 3-Clause License · Copyright (c) 2026, Saketh Chandra."
          control={
            <Button size="xs" variant="outline" onClick={() => void onOpen("license")}>
              <HugeiconsIcon icon={LicenseIcon} className="size-3.5" strokeWidth={1.8} />
              View license
              <HugeiconsIcon icon={ArrowUpRight01Icon} className="size-3" strokeWidth={1.8} />
            </Button>
          }
        />
        <SettingsRow
          title="Scout"
          description="Built-in Character — original Aside-owned mesh, rig, materials, and animations."
        />
        <SettingsRow
          title="Figtree Variable"
          description="UI typeface · SIL Open Font License 1.1 (OFL-1.1), The Figtree Project Authors."
        />
        <SettingsRow
          title="Hugeicons"
          description="UI icon set · MIT License, Hugeicons."
        />
        <SettingsRow
          title="Built with"
          description="Tauri 2, Rust, Three.js, React, and Bun. Local-only — no telemetry or cloud sync."
        />
      </SettingsCard>
    </div>
  );
}
