import type { RayResult } from "./types";

export function drawRay(
    ctx: CanvasRenderingContext2D,
    ray: RayResult,
    progress = 1,
): void {
    if (
        !ray ||
        !Array.isArray(ray.points) ||
        ray.points.length < 2 ||
        !Number.isFinite(progress)
    ) {
        return;
    }

    for (const point of ray.points) {
        if (!point || !Number.isFinite(point.x) || !Number.isFinite(point.y)) {
            return;
        }
    }

    const clampedProgress = Math.max(0, Math.min(1, progress));
    if (clampedProgress === 0) {
        return;
    }

    let totalLength = 0;
    for (let index = 1; index < ray.points.length; index += 1) {
        const previous = ray.points[index - 1];
        const current = ray.points[index];
        totalLength += Math.hypot(current.x - previous.x, current.y - previous.y);
    }

    if (totalLength === 0) {
        return;
    }

    const bounces = Number.isFinite(ray.bounces) ? Math.max(0, ray.bounces) : 0;

    ctx.save();
    ctx.globalAlpha = 1 / (bounces + 1);
    ctx.beginPath();
    ctx.moveTo(ray.points[0].x, ray.points[0].y);

    if (clampedProgress === 1) {
        for (const point of ray.points.slice(1)) {
            ctx.lineTo(point.x, point.y);
        }
    } else {
        let remainingLength = totalLength * clampedProgress;
        for (let index = 1; index < ray.points.length; index += 1) {
            const previous = ray.points[index - 1];
            const current = ray.points[index];
            const segmentLength = Math.hypot(current.x - previous.x, current.y - previous.y);

            if (segmentLength === 0) {
                continue;
            }

            if (remainingLength >= segmentLength) {
                ctx.lineTo(current.x, current.y);
                remainingLength -= segmentLength;
                if (remainingLength === 0) {
                    break;
                }
                continue;
            }

            const segmentProgress = remainingLength / segmentLength;
            ctx.lineTo(
                previous.x + (current.x - previous.x) * segmentProgress,
                previous.y + (current.y - previous.y) * segmentProgress,
            );
            break;
        }
    }

    ctx.stroke();
    ctx.restore();
}