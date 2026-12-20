
import type { RayResult } from "./types";
import { drawRay } from "./renderer";

const DEFAULT_DURATION_MS = 1000;

export class RayAnimator {
    private frameId: number | null = null;
    private runId = 0;
    private running = false;
    private readonly ctx: CanvasRenderingContext2D;

    constructor(ctx: CanvasRenderingContext2D) {
        this.ctx = ctx;
    }

    start(
        rays: readonly RayResult[],
        durationMs = DEFAULT_DURATION_MS,
        onComplete?: () => void,
    ): void {
        if (!Array.isArray(rays)) {
            throw new TypeError("Rays must be an array");
        }

        if (!Number.isFinite(durationMs) || durationMs < 0) {
            throw new RangeError("Animation duration must be a non-negative number");
        }

        this.stop();
        this.ctx.clearRect(0, 0, this.ctx.canvas.width, this.ctx.canvas.height);
        this.running = true;

        const runId = this.runId;
        let startTime: number | null = null;

        const renderFrame = (timestamp: number): void => {
            if (!this.running || runId !== this.runId) {
                return;
            }

            startTime ??= timestamp;

            const progress =
                durationMs === 0
                    ? 1
                    : Math.min((timestamp - startTime) / durationMs, 1);

            this.ctx.clearRect(
                0,
                0,
                this.ctx.canvas.width,
                this.ctx.canvas.height,
            );

            for (const ray of rays) {
                drawRay(this.ctx, ray, progress);
            }

            if (progress === 1) {
                this.running = false;
                this.frameId = null;
                onComplete?.();
                return;
            }

            this.frameId = requestAnimationFrame(renderFrame);
        };

        this.frameId = requestAnimationFrame(renderFrame);
    }

    stop(): void {
        this.running = false;
        this.runId += 1;

        if (this.frameId !== null) {
            cancelAnimationFrame(this.frameId);
            this.frameId = null;
        }
    }
}
