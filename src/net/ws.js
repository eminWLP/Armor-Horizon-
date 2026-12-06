import { createHash } from "node:crypto";

const WS_MAGIC = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

export function attachWebSocketServer(httpServer, { onConnect, onMessage, onClose }) {
  const clients = new Set();

  httpServer.on("upgrade", (req, socket) => {
    const key = req.headers["sec-websocket-key"];
    if (!key) {
      socket.destroy();
      return;
    }

    const accept = createHash("sha1")
      .update(key + WS_MAGIC)
      .digest("base64");

    socket.write(
      [
        "HTTP/1.1 101 Switching Protocols",
        "Upgrade: websocket",
        "Connection: Upgrade",
        `Sec-WebSocket-Accept: ${accept}`,
        "",
        ""
      ].join("\r\n")
    );

    const client = {
      socket,
      buffer: Buffer.alloc(0),
      send(data) {
        if (socket.destroyed) return;
        const text = typeof data === "string" ? data : JSON.stringify(data);
        socket.write(encodeTextFrame(text));
      },
      close() {
        if (!socket.destroyed) socket.end();
      }
    };

    clients.add(client);
    onConnect?.(client, req);

    socket.on("data", chunk => {
      client.buffer = Buffer.concat([client.buffer, chunk]);
      while (client.buffer.length >= 2) {
        const frame = decodeFrame(client.buffer);
        if (!frame) break;
        client.buffer = client.buffer.subarray(frame.totalLength);

        if (frame.opcode === 0x8) {
          socket.end();
          break;
        }
        if (frame.opcode === 0x9) {
          // Ping -> Pong
          socket.write(encodeControlFrame(0xA, frame.payload));
          continue;
        }
        if (frame.opcode === 0x1 || frame.opcode === 0x0) {
          onMessage?.(client, frame.payload.toString("utf8"));
        }
      }
    });

    const cleanup = () => {
      if (clients.delete(client)) {
        onClose?.(client);
      }
    };
    socket.on("close", cleanup);
    socket.on("error", cleanup);
  });

  return {
    clients,
    broadcast(data) {
      const text = typeof data === "string" ? data : JSON.stringify(data);
      const frame = encodeTextFrame(text);
      for (const client of clients) {
        if (!client.socket.destroyed) {
          client.socket.write(frame);
        }
      }
    }
  };
}

function encodeTextFrame(text) {
  const payload = Buffer.from(text, "utf8");
  const len = payload.length;
  let header;

  if (len < 126) {
    header = Buffer.alloc(2);
    header[0] = 0x81;
    header[1] = len;
  } else if (len < 65536) {
    header = Buffer.alloc(4);
    header[0] = 0x81;
    header[1] = 126;
    header.writeUInt16BE(len, 2);
  } else {
    header = Buffer.alloc(10);
    header[0] = 0x81;
    header[1] = 127;
    header.writeBigUInt64BE(BigInt(len), 2);
  }
  return Buffer.concat([header, payload]);
}

function encodeControlFrame(opcode, payload) {
  const len = Math.min(125, payload.length);
  const header = Buffer.from([0x80 | opcode, len]);
  return Buffer.concat([header, payload.subarray(0, len)]);
}

function decodeFrame(buffer) {
  if (buffer.length < 2) return null;
  const first = buffer[0];
  const second = buffer[1];
  const opcode = first & 0x0f;
  const masked = (second & 0x80) !== 0;
  let payloadLen = second & 0x7f;
  let offset = 2;

  if (payloadLen === 126) {
    if (buffer.length < 4) return null;
    payloadLen = buffer.readUInt16BE(2);
    offset = 4;
  } else if (payloadLen === 127) {
    if (buffer.length < 10) return null;
    payloadLen = Number(buffer.readBigUInt64BE(2));
    offset = 10;
  }

  const maskLen = masked ? 4 : 0;
  if (buffer.length < offset + maskLen + payloadLen) return null;

  let payload = Buffer.from(buffer.subarray(offset + maskLen, offset + maskLen + payloadLen));
  if (masked) {
    const mask = buffer.subarray(offset, offset + 4);
    for (let i = 0; i < payload.length; i += 1) {
      payload[i] ^= mask[i % 4];
    }
  }

  return {
    opcode,
    payload,
    totalLength: offset + maskLen + payloadLen
  };
}
