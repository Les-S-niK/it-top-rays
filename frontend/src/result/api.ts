import type {
    ApiErrorBody,
    SimulationRequest,
    SimulationResponse,
} from "./types";

const SIMULATE_URL = "/api/simulate";

function isApiErrorBody(body: unknown): body is ApiErrorBody {
    if (typeof body !== "object" || body === null || !("error" in body)) {
        return false;
    }

    const error = body.error;
    return (
        typeof error === "object" &&
        error !== null &&
        "code" in error &&
        typeof error.code === "string" &&
        "message" in error &&
        typeof error.message === "string" &&
        (!("field" in error) || typeof error.field === "string")
    );
}

export async function simulate(
    request: SimulationRequest,
): Promise<SimulationResponse> {
    const response = await fetch(SIMULATE_URL, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(request),
    });

    if (!response.ok) {
        let body: unknown;
        try {
            body = await response.json();
        } catch (error) {
            if (!(error instanceof SyntaxError)) {
                throw error;
            }

            throw new Error(`Ошибка сервера (HTTP ${response.status})`);
        }

        if (isApiErrorBody(body)) {
            throw new Error(body.error.message);
        }

        throw new Error(`Ошибка сервера (HTTP ${response.status})`);
    }

    try {
        return (await response.json()) as SimulationResponse;
    } catch (error) {
        if (!(error instanceof SyntaxError)) {
            throw error;
        }

        throw new Error("Сервер вернул некорректный JSON");
    }
}