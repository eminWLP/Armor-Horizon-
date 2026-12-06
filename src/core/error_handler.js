export class AppError extends Error {
  constructor(message, { code = "ERR_INTERNAL", statusCode = 500, context = {} } = {}) {
    super(message);
    this.name = "AppError";
    this.code = code;
    this.statusCode = statusCode;
    this.context = context;
    this.timestamp = new Date().toISOString();
  }
}

export class GlobalErrorHandler {
  constructor({ maxEntries = 100, logger = console.error } = {}) {
    this.maxEntries = maxEntries;
    this.logger = logger;
    this.entries = [];
    this.totalErrors = 0;
    this.bySource = Object.create(null);
    this.#installed = false;
    this.#seq = 1;
  }

  #installed;
  #seq;

  capture(err, { source = "server", context = {} } = {}) {
    const normalized = err instanceof Error
      ? err
      : new Error(typeof err === "string" ? err : "Bilinmeyen hata");
    const code = err instanceof AppError ? err.code : "ERR_INTERNAL";
    const statusCode = err instanceof AppError ? err.statusCode : 500;
    const record = {
      id: `err-${this.#seq++}`,
      timestamp: new Date().toISOString(),
      source: String(source).slice(0, 48),
      code: String(code).slice(0, 48),
      statusCode,
      message: String(normalized.message || "Internal error").slice(0, 300),
      context: { ...(err instanceof AppError ? err.context : {}), ...context }
    };

    this.totalErrors += 1;
    this.bySource[record.source] = (this.bySource[record.source] ?? 0) + 1;
    this.entries.unshift(record);
    if (this.entries.length > this.maxEntries) {
      this.entries.length = this.maxEntries;
    }

    this.logger?.(`[GLOBAL_ERROR] [${record.id}] (${record.source}/${record.code}): ${record.message}`);
    return record;
  }

  toHttpPayload(err, source = "http") {
    const record = this.capture(err, { source });
    return {
      statusCode: record.statusCode,
      body: {
        ok: false,
        error: {
          id: record.id,
          code: record.code,
          message: record.statusCode >= 500 ? "Sunucu içi hata oluştu." : record.message
        }
      }
    };
  }

  wrapHttpHandler(handler) {
    return async (request, response) => {
      try {
        await handler(request, response);
      } catch (err) {
        const { statusCode, body } = this.toHttpPayload(err, "http");
        if (!response.headersSent) {
          response.writeHead(statusCode, { "content-type": "application/json" });
        }
        if (!response.writableEnded) {
          response.end(JSON.stringify(body));
        }
      }
    };
  }

  installProcessHandlers() {
    if (this.#installed) return;
    this.#installed = true;
    process.on("uncaughtException", err => {
      this.capture(err, { source: "uncaughtException" });
    });
    process.on("unhandledRejection", reason => {
      this.capture(reason, { source: "unhandledRejection" });
    });
  }

  getSummary() {
    return {
      totalErrors: this.totalErrors,
      bySource: { ...this.bySource },
      recent: this.entries.slice(0, 20)
    };
  }
}

export const globalErrorHandler = new GlobalErrorHandler();
