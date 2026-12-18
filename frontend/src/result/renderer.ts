import type {
    RayResult,
} from "./types";

export function drawRay(
    ctx: CanvasRenderingContext2D,
    ray: RayResult,
): void {
    if (
        !Array.isArray(ray.points) ||
        ray.points.length < 2 ||
        ray.points.some((point) => !point || !Number.isFinite(point.x) || !Number.isFinite(point.y))
    ) {
        return;
    }

    const bounces = Number.isFinite(ray.bounces) ? Math.max(0, ray.bounces) : 0;

    ctx.save();
    ctx.globalAlpha = 1 / (bounces + 1);
    ctx.beginPath();
    ctx.moveTo(ray.points[0].x, ray.points[0].y);

    for (const point of ray.points.slice(1)) {
        ctx.lineTo(point.x, point.y);
    }

    ctx.stroke();
    ctx.restore();
}