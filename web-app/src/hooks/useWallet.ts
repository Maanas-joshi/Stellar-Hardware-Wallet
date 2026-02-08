import { useState, useCallback, useRef } from 'react'

type Command =
  | { cmd: 'ping' }
  | { cmd: 'get_public_key' }
  | { cmd: 'show_qr' }
  | { cmd: 'sign'; tx: string; chain: string; amount?: string; recipient?: string; tx_type?: string }

type Response =
  | { status: string }
  | { public_key: string }
  | { signature: string }
  | { error: string }

export function useWallet() {
  const [connected, setConnected] = useState(false)
  const [publicKey, setPublicKey] = useState('')
  const portRef = useRef<SerialPort | null>(null)
  const readerRef = useRef<ReadableStreamDefaultReader<Uint8Array> | null>(null)
  const writerRef = useRef<WritableStreamDefaultWriter<Uint8Array> | null>(null)

  const send = useCallback(async (cmd: Command): Promise<Response> => {
    if (!writerRef.current || !readerRef.current) {
      throw new Error('not connected')
    }
    const payload = JSON.stringify(cmd) + '\n'
    await writerRef.current.write(new TextEncoder().encode(payload))

    let buffer = ''
    while (true) {
      const { value, done } = await readerRef.current.read()
      if (done) break
      buffer += new TextDecoder().decode(value)
      if (buffer.includes('\n')) {
        const line = buffer.split('\n')[0]
        return JSON.parse(line)
      }
    }
    throw new Error('no response')
  }, [])

  const connect = useCallback(async () => {
    try {
      const port = await navigator.serial.requestPort()
      await port.open({ baudRate: 115200 })
      portRef.current = port
      readerRef.current = port.readable!.getReader()
      writerRef.current = port.writable!.getWriter()

      const resp = await send({ cmd: 'get_public_key' })
      if ('public_key' in resp) {
        setPublicKey(resp.public_key)
        setConnected(true)
        return true
      }
      throw new Error('failed to get public key')
    } catch (e) {
      console.error('connect failed:', e)
      return false
    }
  }, [send])

  const disconnect = useCallback(async () => {
    if (readerRef.current) {
      await readerRef.current.cancel()
      readerRef.current.releaseLock()
    }
    if (writerRef.current) {
      writerRef.current.releaseLock()
    }
    if (portRef.current) {
      await portRef.current.close()
    }
    portRef.current = null
    readerRef.current = null
    writerRef.current = null
    setConnected(false)
    setPublicKey('')
  }, [])

  const sign = useCallback(async (
    tx: string,
    chain: string,
    details?: { amount?: string; recipient?: string; tx_type?: string }
  ): Promise<string> => {
    const resp = await send({
      cmd: 'sign',
      tx,
      chain,
      amount: details?.amount,
      recipient: details?.recipient,
      tx_type: details?.tx_type
    })
    if ('signature' in resp) return resp.signature
    throw new Error('error' in resp ? resp.error : 'signing failed')
  }, [send])

  const showQr = useCallback(async () => {
    await send({ cmd: 'show_qr' })
  }, [send])

  return { connected, publicKey, connect, disconnect, sign, showQr }
}
