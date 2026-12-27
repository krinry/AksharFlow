import {
  BarChart3,
  Clock,
  Compass,
  Globe,
  Keyboard,
  Maximize2,
  Minimize2,
  Moon,
  SlidersHorizontal,
  Sparkles,
  Sun,
  Volume2,
  VolumeX,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import type { LayoutKind } from "@/lib/bindings";
import { getDictionary } from "@/i18n/useTranslation";
import { useTypingStore, type NavTab } from "@/stores/useTypingStore";
import type { SoundProfile } from "@/audio/soundEngine";
import { cn } from "@/lib/utils";

const LAYOUTS: LayoutKind[] = ["en_qwerty", "hi_inscript", "hi_remington_gail"];
const SOUND_PROFILES: SoundProfile[] = ["off", "blue", "brown", "red", "thock"];

export function TopBar() {
  const activeTab = useTypingStore((s) => s.activeTab);
  const layout = useTypingStore((s) => s.layout);
  const uiLang = useTypingStore((s) => s.uiLang);
  const theme = useTypingStore((s) => s.theme);
  const soundProfile = useTypingStore((s) => s.soundProfile);
  const zenMode = useTypingStore((s) => s.zenMode);
  const setActiveTab = useTypingStore((s) => s.setActiveTab);
  const setLayout = useTypingStore((s) => s.setLayout);
  const setUiLang = useTypingStore((s) => s.setUiLang);
  const toggleTheme = useTypingStore((s) => s.toggleTheme);
  const setSoundProfile = useTypingStore((s) => s.setSoundProfile);
  const toggleZenMode = useTypingStore((s) => s.toggleZenMode);
  const setSettingsModalOpen = useTypingStore((s) => s.setSettingsModalOpen);

  const t = getDictionary(uiLang);

  if (zenMode && activeTab !== "analytics") {
    return (
      <header className="flex h-12 items-center justify-end px-5">
        <Button type="button" variant="ghost" size="sm" onClick={toggleZenMode}>
          <Minimize2 className="h-3.5 w-3.5" aria-hidden="true" />
          {t.typing.exitZen}
        </Button>
      </header>
    );
  }

  const navItems: { id: NavTab; label: string; shortLabel: string; icon: React.ReactNode }[] = [
    {
      id: "jungle",
      label: t.nav.jungle,
      shortLabel: uiLang === "hi" ? "जंगल" : "Jungle",
      icon: <Compass className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />,
    },
    {
      id: "adaptive",
      label: t.nav.adaptive,
      shortLabel: uiLang === "hi" ? "एडैप्टिव" : "Adaptive",
      icon: <Sparkles className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />,
    },
    {
      id: "exam",
      label: t.nav.exam,
      shortLabel: uiLang === "hi" ? "परीक्षा" : "Exam",
      icon: <Clock className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />,
    },
    {
      id: "analytics",
      label: t.nav.analytics,
      shortLabel: uiLang === "hi" ? "विश्लेषण" : "Stats",
      icon: <BarChart3 className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />,
    },
  ];

  return (
    <header className="sticky top-0 z-30 flex h-14 w-full flex-nowrap items-center justify-between gap-2 overflow-x-auto border-b border-border/70 bg-card/85 px-4 backdrop-blur-md">
      {/* Brand (stays single-line, tagline appears only on extra-wide displays) */}
      <div className="flex shrink-0 items-center gap-2.5">
        <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-primary/15 text-primary ring-1 ring-primary/30">
          <Keyboard className="h-4 w-4" aria-hidden="true" />
        </div>
        <div className="min-w-0 leading-tight">
          <div className="flex items-baseline gap-1.5 whitespace-nowrap">
            <h1 className="text-sm font-bold tracking-tight">{t.appName}</h1>
            <span className="hidden text-[11px] font-medium text-muted-foreground 2xl:inline">
              अक्षर-फ्लो
            </span>
          </div>
          <p className="hidden truncate text-[10px] text-muted-foreground 2xl:block">{t.tagline}</p>
        </div>
      </div>

      {/* Mode Navigation Tabs (single-row, no wrap) */}
      <nav
        aria-label="Workspace modes"
        className="flex shrink-0 flex-nowrap items-center rounded-xl border border-border bg-muted/60 p-0.5"
      >
        {navItems.map((item) => {
          const active = activeTab === item.id;
          return (
            <button
              key={item.id}
              type="button"
              aria-current={active ? "page" : undefined}
              title={item.label}
              onClick={() => void setActiveTab(item.id)}
              className={cn(
                "inline-flex h-8 shrink-0 items-center gap-1.5 whitespace-nowrap rounded-lg px-2.5 text-xs font-semibold transition-all cursor-pointer",
                active
                  ? "bg-card text-primary shadow-xs ring-1 ring-border/70"
                  : "text-muted-foreground hover:text-foreground",
              )}
            >
              {item.icon}
              <span className="hidden xl:inline">{item.label}</span>
              <span className="xl:hidden">{item.shortLabel}</span>
            </button>
          );
        })}
      </nav>

      {/* Right controls: compact layout select + utilities (never wraps) */}
      <div className="flex shrink-0 flex-nowrap items-center gap-1.5">
        <select
          aria-label="Keyboard Layout"
          title="Keyboard Layout"
          value={layout}
          onChange={(e) => void setLayout(e.target.value as LayoutKind)}
          className="h-8 max-w-[170px] shrink-0 rounded-lg border border-border bg-background px-2 text-xs font-medium text-foreground focus:outline-none focus:ring-2 focus:ring-primary/40 cursor-pointer"
        >
          {LAYOUTS.map((item) => (
            <option key={item} value={item} className="bg-card text-foreground">
              {t.layouts[item]}
            </option>
          ))}
        </select>

        <div className="flex h-8 shrink-0 items-center gap-1 rounded-lg border border-border bg-background px-2">
          {soundProfile === "off" ? (
            <VolumeX className="h-3.5 w-3.5 shrink-0 text-muted-foreground" aria-hidden="true" />
          ) : (
            <Volume2 className="h-3.5 w-3.5 shrink-0 text-primary" aria-hidden="true" />
          )}
          <select
            aria-label={t.sound.label}
            title={t.sound.label}
            value={soundProfile}
            onChange={(e) => setSoundProfile(e.target.value as SoundProfile)}
            className="w-[74px] bg-transparent text-xs font-medium text-foreground focus:outline-none cursor-pointer xl:w-auto"
          >
            {SOUND_PROFILES.map((p) => (
              <option key={p} value={p} className="bg-card text-foreground">
                {t.sound[p]}
              </option>
            ))}
          </select>
        </div>

        <Button
          type="button"
          variant="outline"
          size="sm"
          className="h-8 shrink-0 whitespace-nowrap px-2.5"
          onClick={() => setUiLang(uiLang === "en" ? "hi" : "en")}
          aria-label="Switch UI Language"
          title="Switch UI Language"
        >
          <Globe className="h-3.5 w-3.5" aria-hidden="true" />
          {uiLang === "en" ? "हिं" : "EN"}
        </Button>

        <Button
          type="button"
          variant="outline"
          size="icon"
          className="h-8 w-8 shrink-0"
          onClick={toggleTheme}
          aria-label={theme === "dark" ? t.theme.light : t.theme.dark}
          title={theme === "dark" ? t.theme.light : t.theme.dark}
        >
          {theme === "dark" ? (
            <Sun className="h-3.5 w-3.5" aria-hidden="true" />
          ) : (
            <Moon className="h-3.5 w-3.5" aria-hidden="true" />
          )}
        </Button>

        <Button
          type="button"
          variant="outline"
          size="icon"
          className="h-8 w-8 shrink-0"
          onClick={() => setSettingsModalOpen(true)}
          aria-label={t.settings.title}
          title={t.settings.title}
        >
          <SlidersHorizontal className="h-3.5 w-3.5" aria-hidden="true" />
        </Button>

        {activeTab !== "analytics" && (
          <Button
            type="button"
            variant="outline"
            size="sm"
            className="h-8 shrink-0 whitespace-nowrap px-2 xl:px-2.5"
            onClick={toggleZenMode}
            aria-label={t.typing.zenMode}
            title={t.typing.zenMode}
          >
            <Maximize2 className="h-3.5 w-3.5" aria-hidden="true" />
            <span className="hidden xl:inline">{t.typing.zenMode}</span>
          </Button>
        )}
      </div>
    </header>
  );
}
