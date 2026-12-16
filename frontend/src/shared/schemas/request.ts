// API-контракт для взаимодействия с Back-end частью.
// Не менять локально
// Все изменения только через согласование.

export type ObjectType = "square" | "triangle" | "circle";
export type TriangleOrientation = "up" | "down";

export interface SimulationRequest {
    scene: { width: number; height: number };
    sources: Source[];
    objects: SceneObject[];
    settings: SimulationSettings;
}

export interface Source {
    id: string;
    x: number;
    y: number;
}

export interface SceneObject {
    id: string;
    type: ObjectType;
    x: number;
    y: number;
    size?: number;
    radius?: number;
    orientation?: TriangleOrientation;
}

export interface SimulationSettings {
    raysPerSource: number;
    reflectionChance: number;
    maxBounces?: number;
    maxDistance?: number;
}
