// API-контракт для взаимодействия с Back-end частью.
// Не менять локально
// Все изменения только через согласование.

export type TerminationReason = "absorbed" | "max_bounces" | "max_distance";

export interface SimulationResponse {
    scene: { width: number; height: number };
    rays: RayResult[];
    stats: SimulationStats;
}

export interface RayResult {
    sourceId: string;
    rayIndex: number;
    angle: number;
    points: RayPoint[];
    bounces: number;
    absorbed: boolean;
    terminationReason: TerminationReason;
}

export interface RayPoint {
    x: number;
    y: number;
}

export interface SimulationStats {
    totalRays: number;
    totalBounces: number;
    totalAbsorbed: number;
    totalTerminatedByLimit: number;
    simulationTimeMs: number;
}

export interface ApiErrorBody {
    error: {
        code: string;
        message: string;
        field?: string;
    };
}
