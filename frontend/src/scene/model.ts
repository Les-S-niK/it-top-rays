import type {
    ObjectType,
    SceneObject,
    SimulationRequest,
    SimulationSettings,
    Source,
    TriangleOrientation,
  } from "../shared/schemas/request";
  
  export interface ObjectExtras {
    size?: number;
    radius?: number;
    orientation?: TriangleOrientation;
  }
  
  export type SceneState = SimulationRequest;
  
  export interface SceneModel {
    addSource(x: number, y: number): Source;
    addObject(
      type: ObjectType,
      x: number,
      y: number,
      extras?: ObjectExtras,
    ): SceneObject;
    removeById(id: string): boolean;
    updateSettings(patch: Partial<SimulationSettings>): void;
    setSceneSize(width: number, height: number): void;
    getState(): SceneState;
    toRequest(): SimulationRequest;
  }
  
  const DEFAULT_SETTINGS: SimulationSettings = {
    raysPerSource: 100,
    reflectionChance: 0.5,
  };
  
  export function createSceneModel(
    initialSettings?: Partial<SimulationSettings>,
  ): SceneModel {
    const sources: Source[] = [];
    const objects: SceneObject[] = [];
    let settings: SimulationSettings = {
      ...DEFAULT_SETTINGS,
      ...initialSettings,
    };
    let sceneWidth = 0;
    let sceneHeight = 0;
    let sourceCounter = 0;
    let objectCounter = 0;
  
    function nextSourceId(): string {
      sourceCounter += 1;
      return `src_${sourceCounter}`;
    }
  
    function nextObjectId(): string {
      objectCounter += 1;
      return `obj_${objectCounter}`;
    }
  
    function addSource(x: number, y: number): Source {
      const source: Source = { id: nextSourceId(), x, y };
      sources.push(source);
      return { ...source };
    }
  
    function addObject(
      type: ObjectType,
      x: number,
      y: number,
      extras: ObjectExtras = {},
    ): SceneObject {
      const obj: SceneObject = {
        id: nextObjectId(),
        type,
        x,
        y,
        ...extras,
      };
      objects.push(obj);
      return { ...obj };
    }
  
    function removeById(id: string): boolean {
      const sourceIndex = sources.findIndex((s) => s.id === id);
      if (sourceIndex !== -1) {
        sources.splice(sourceIndex, 1);
        return true;
      }
      const objectIndex = objects.findIndex((o) => o.id === id);
      if (objectIndex !== -1) {
        objects.splice(objectIndex, 1);
        return true;
      }
      return false;
    }
  
    function updateSettings(patch: Partial<SimulationSettings>): void {
      settings = { ...settings, ...patch };
    }
  
    function setSceneSize(width: number, height: number): void {
      sceneWidth = width;
      sceneHeight = height;
    }
  
    function getState(): SceneState {
      return {
        scene: { width: sceneWidth, height: sceneHeight },
        sources: sources.map((s) => ({ ...s })),
        objects: objects.map((o) => ({ ...o })),
        settings: { ...settings },
      };
    }
  
    function toRequest(): SimulationRequest {
      return getState();
    }
  
    return {
      addSource,
      addObject,
      removeById,
      updateSettings,
      setSceneSize,
      getState,
      toRequest,
    };
  }