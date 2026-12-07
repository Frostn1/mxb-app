import { useCallback, useEffect, useRef, useState } from "react";
import { ViewerPanel } from "@frost/shared/Components/Viewer/ViewerPanel";
import type { CaptureFn } from "@frost/shared/Components/Viewer/ModelViewer";
import { downscaleThumb, putPresetThumb } from "./presetThumbs";
import { thumbQueue } from "./presetThumbQueue";

const frames = () => new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));

export default function ThumbRenderer() {
  const [, redraw] = useState(0);
  useEffect(() => thumbQueue.subscribe(() => redraw((n) => n + 1)), []);
  const job = thumbQueue.first();
  return job ? <JobRenderer key={job.key} job={job} /> : null;
}

function JobRenderer({ job }: { job: NonNullable<ReturnType<typeof thumbQueue.first>> }) {
  const capture = useRef<CaptureFn | null>(null);
  const [ready, setReady] = useState(false);
  const onCaptureReady = useCallback((fn: CaptureFn | null) => { capture.current = fn; setReady(!!fn); }, []);
  const [busy, setBusy] = useState(true);

  useEffect(() => {
    if (!job || !ready || busy) return;
    let alive = true;
    void (async () => {
      // "Not busy" means the meshes are in; textures still stream after that. Take a frame
      // until two in a row match, so a card never keeps a grey, half-painted model.
      let src: string | null = null;
      for (let i = 0; i < 16 && alive; i += 1) {
        await frames();
        await new Promise((resolve) => setTimeout(resolve, 600));
        const png = capture.current?.(1);
        const next = png ? await downscaleThumb(png).catch(() => null) : null;
        const settled = next !== null && next === src;
        src = next;
        if (settled) break;
      }
      if (!alive) return;
      if (src) await putPresetThumb(job.key, src);
      thumbQueue.finish(job.key, src);
    })();
    return () => { alive = false; };
  }, [job, ready, busy]);

  useEffect(() => {
    const timeout = setTimeout(() => thumbQueue.finish(job.key, null), 20000);
    return () => clearTimeout(timeout);
  }, [job]);

  return <div aria-hidden className="pointer-events-none fixed left-[-10000px] top-0 h-[420px] w-[480px]">
    <ViewerPanel key={job.key} readOnly loadout={job.loadout} riderOnly={!job.showBike} bikeId={job.showBike ? job.bike : undefined} bikeVariant={job.variant} tyres={job.tyres} onCaptureReady={onCaptureReady} onBusyChange={setBusy} className="h-full [&>div:nth-child(2)]:!min-h-0" />
  </div>;
}
