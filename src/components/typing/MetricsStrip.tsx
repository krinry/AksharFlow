import { AlertTriangle, Crosshair, Map, RotateCcw } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { getDictionary } from "@/i18n/useTranslation";
import { useTypingStore } from "@/stores/useTypingStore";

function formatDuration(ms: number): string {
  const totalSecs = Math.floor(ms / 1000);
  const mins = Math.floor(totalSecs / 60);
  const secs = totalSecs % 60;
  return `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
}

export function MetricsStrip() {
  const metrics = useTypingStore((s) => s.metrics);
  const graphemes = useTypingStore((s) => s.graphemes);
  const graphemeIndex = useTypingStore((s) => s.graphemeIndex);
  const lineIndex = useTypingStore((s) => s.lineIndex);
  const layout = useTypingStore((s) => s.layout);
  const practiceMode = useTypingStore((s) => s.practiceMode);
  const activeLessonMeta = useTypingStore((s) => s.activeLessonMeta);
  const capsLock = useTypingStore((s) => s.capsLock);
  const pendingImePreview = useTypingStore((s) => s.pendingImePreview);
  const uiLang = useTypingStore((s) => s.uiLang);
  const initSession = useTypingStore((s) => s.initSession);
  const restartActiveLesson = useTypingStore((s) => s.restartActiveLesson);
  const exitActiveLessonToMap = useTypingStore((s) => s.exitActiveLessonToMap);

  const t = getDictionary(uiLang);
  const isHindi = layout !== "en_qwerty";

  // Compute active internal micro-stage inside multi-stage Jungle lessons.
  const stageMarkers = activeLessonMeta?.stage_markers ?? [];
  let activeStageText: string | null = null;
  if (practiceMode === "jungle" && stageMarkers.length > 0 && graphemes.length > 0) {
    const wordsSoFar = graphemes.slice(0, graphemeIndex).filter((g) => g === " ").length;
    let stageIdx = 0;
    for (let i = 0; i < stageMarkers.length; i++) {
      if (wordsSoFar >= stageMarkers[i].start_word_index) stageIdx = i;
    }
    const marker = stageMarkers[stageIdx];
    activeStageText = `${t.jungle.stageLabel} ${stageIdx + 1}/${stageMarkers.length} · ${
      uiLang === "hi" ? marker.label_hi : marker.label_en
    }`;
  }

  const realAcc = metrics.real_accuracy ?? metrics.accuracy ?? 100;
  const finalAcc = metrics.final_accuracy ?? metrics.accuracy ?? 100;

  return (
    <div className="flex flex-wrap items-center justify-between gap-3">
      <div className="flex flex-wrap items-center gap-2 sm:gap-3">
        <MetricPill label={t.metrics.netWpm} value={String(Math.round(metrics.net_wpm ?? 0))} highlight />
        <MetricPill label={t.metrics.grossWpm} value={String(Math.round(metrics.gross_wpm ?? 0))} />
        <MetricPill
          label={t.metrics.realAccuracy}
          value={`${realAcc.toFixed(1)}%`}
          title={`${t.metrics.realAccuracy}: ${realAcc.toFixed(1)}% · ${t.metrics.finalAccuracy}: ${finalAcc.toFixed(1)}%`}
        />
        {Math.abs(finalAcc - realAcc) >= 0.5 && (
          <MetricPill label={t.metrics.finalAccuracy} value={`${finalAcc.toFixed(1)}%`} />
        )}
        <MetricPill label={t.metrics.consistency} value={`${Math.round(metrics.consistency ?? 100)}%`} />
        {activeStageText ? (
          <Badge variant="accent">{activeStageText}</Badge>
        ) : (
          <MetricPill label={t.metrics.line} value={`#${lineIndex + 1}`} />
        )}
        <MetricPill label={t.metrics.time} value={formatDuration(metrics.elapsed_ms)} />
      </div>

      <div className="flex flex-wrap items-center gap-2">
        {practiceMode === "weak_drill" && (
          <Badge variant="accent">
            <Crosshair className="h-3.5 w-3.5" aria-hidden="true" />
            <span>{t.typing.weakDrillActive}</span>
          </Badge>
        )}

        {practiceMode === "jungle" && activeLessonMeta && (
          <Button type="button" variant="outline" size="sm" onClick={exitActiveLessonToMap}>
            <Map className="h-3.5 w-3.5" aria-hidden="true" />
            <span>{t.jungle.backToMap}</span>
          </Button>
        )}

        {capsLock && (
          <Badge variant="warning" title={isHindi ? t.typing.capsLockHindiHint : undefined}>
            <AlertTriangle className="h-3.5 w-3.5" aria-hidden="true" />
            <span>{t.typing.capsLockOn}</span>
            {isHindi && (
              <span className="hidden opacity-80 sm:inline">· {t.typing.capsLockHindiHint}</span>
            )}
          </Badge>
        )}

        {pendingImePreview && (
          <Badge variant="accent">
            <span>{t.typing.pendingShortI}</span>
            <span className="font-[family-name:var(--font-devanagari)] text-sm font-bold">
              {pendingImePreview}
            </span>
          </Badge>
        )}

        {practiceMode !== "exam" && (
          <Button
            type="button"
            variant="secondary"
            size="sm"
            onClick={() =>
              void (practiceMode === "jungle" ? restartActiveLesson() : initSession())
            }
            title={t.typing.restartShortcut}
          >
            <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
            <span>
              {practiceMode === "jungle"
                ? t.typing.restartLesson
                : practiceMode === "weak_drill"
                  ? t.typing.exitDrill
                  : t.typing.restart}
            </span>
          </Button>
        )}
      </div>
    </div>
  );
}

function MetricPill({
  label,
  value,
  highlight = false,
  title,
}: {
  label: string;
  value: string;
  highlight?: boolean;
  title?: string;
}) {
  return (
    <div
      title={title}
      className="flex items-baseline gap-2 rounded-xl border border-border bg-card px-3 py-1.5 shadow-2xs"
    >
      <span className="text-[11px] font-medium uppercase tracking-wider text-muted-foreground">
        {label}
      </span>
      <span
        className={
          highlight
            ? "font-mono text-lg font-bold tabular-nums text-primary"
            : "font-mono text-sm font-semibold tabular-nums text-foreground"
        }
      >
        {value}
      </span>
    </div>
  );
}
