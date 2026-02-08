/// <reference types="vite/client" />

interface SerialPort {
  readable: ReadableStream<Uint8Array>
  writable: WritableStream<Uint8Array>
  open(options: { baudRate: number }): Promise<void>
  close(): Promise<void>
}

interface Serial {
  requestPort(): Promise<SerialPort>
}

interface Navigator {
  serial: Serial
}
