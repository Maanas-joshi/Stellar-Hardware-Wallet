import { useState, useEffect } from 'react'
import FaultyTerminal from './components/FaultyTerminal'
import { useWallet } from './hooks/useWallet'
import { getBalance, buildPaymentTx, submitTx, validateAddress } from './lib/stellar'
import { getVaultBalance, buildDepositTx, buildWithdrawTx, buildSwapTx, buildTrustlineTx, hasUsdcTrustline, getVaultAddress, getPoolReserves, getSwapQuote, getUsdcBalance } from './lib/vault'

type Status = { msg: string; type: 'normal' | 'error' | 'success' }
type Mode = 'basic' | 'vault' | 'swap'

function shortAddr(addr: string): string {
  if (!addr || addr.length < 16) return addr
  return addr.slice(0, 8) + '...' + addr.slice(-8)
}

export default function App() {
  const { connected, publicKey, connect, disconnect, sign, showQr } = useWallet()
  const [balance, setBalance] = useState('-')
  const [poolBal, setPoolBal] = useState('-')
  const [recipient, setRecipient] = useState('')
  const [amount, setAmount] = useState('')
  const [memo, setMemo] = useState('')
  const [status, setStatus] = useState<Status>({ msg: 'Ready', type: 'normal' })
  const [loading, setLoading] = useState(false)
  const [mode, setMode] = useState<Mode>('basic')
  const [swapDirection, setSwapDirection] = useState<'xlm_to_usdc' | 'usdc_to_xlm'>('xlm_to_usdc')
  const [swapQuote, setSwapQuote] = useState('-')
  const [reserves, setReserves] = useState({ xlm: 1000, usdc: 1000 })
  const [hasTrustline, setHasTrustline] = useState(false)
  const [usdcBal, setUsdcBal] = useState('0')
  const [lastTxHash, setLastTxHash] = useState('')
  const [xlmPrice, setXlmPrice] = useState<number | null>(null)

  const serialSupported = 'serial' in navigator

  // fetch XLM price
  useEffect(() => {
    const fetchPrice = async () => {
      try {
        const res = await fetch('https://api.coingecko.com/api/v3/simple/price?ids=stellar&vs_currencies=usd')
        const data = await res.json()
        setXlmPrice(data.stellar.usd)
      } catch { /* ignore */ }
    }
    fetchPrice()
    const interval = setInterval(fetchPrice, 30000) // update every 30s
    return () => clearInterval(interval)
  }, [])

  useEffect(() => {
    if (publicKey) {
      getBalance(publicKey).then(b => setBalance(b + ' XLM')).catch(() => setBalance('error'))
      getVaultBalance().then(b => setPoolBal(b + ' XLM')).catch(() => setPoolBal('0 XLM'))
      hasUsdcTrustline(publicKey).then(setHasTrustline)
      getUsdcBalance(publicKey).then(b => setUsdcBal(b)).catch(() => setUsdcBal('0'))
    }
    getPoolReserves().then(r => {
      setReserves({ xlm: parseFloat(r.xlm) || 1000, usdc: parseFloat(r.usdc) || 1000 })
    })
  }, [publicKey])

  useEffect(() => {
    if (amount && !isNaN(parseFloat(amount)) && parseFloat(amount) > 0) {
      const amtIn = parseFloat(amount)
      const xlmToUsdc = swapDirection === 'xlm_to_usdc'
      const out = getSwapQuote(amtIn, xlmToUsdc, reserves.xlm, reserves.usdc)
      setSwapQuote(out.toFixed(4))
    } else {
      setSwapQuote('-')
    }
  }, [amount, swapDirection, reserves])

  const refreshBalances = async () => {
    if (publicKey) {
      getBalance(publicKey).then(b => setBalance(b + ' XLM'))
      getVaultBalance().then(b => setPoolBal(b + ' XLM'))
      hasUsdcTrustline(publicKey).then(setHasTrustline)
      getUsdcBalance(publicKey).then(b => setUsdcBal(b))
    }
    getPoolReserves().then(r => {
      setReserves({ xlm: parseFloat(r.xlm) || 1000, usdc: parseFloat(r.usdc) || 1000 })
    })
  }

  const handleConnect = async () => {
    if (connected) {
      await disconnect()
      setBalance('-')
      setPoolBal('-')
      return
    }
    setStatus({ msg: 'Connecting...', type: 'normal' })
    const ok = await connect()
    setStatus(ok ? { msg: 'Connected', type: 'success' } : { msg: 'Connection failed', type: 'error' })
  }

  const handleSend = async () => {
    if (!recipient.trim()) { setStatus({ msg: 'Enter recipient', type: 'error' }); return }
    if (!validateAddress(recipient.trim())) { setStatus({ msg: 'Invalid address', type: 'error' }); return }
    if (!amount || isNaN(parseFloat(amount)) || parseFloat(amount) <= 0) { setStatus({ msg: 'Invalid amount', type: 'error' }); return }

    setLoading(true)
    try {
      setStatus({ msg: 'Building tx...', type: 'normal' })
      const { tx, hash: txHash } = await buildPaymentTx(publicKey, recipient.trim(), amount, memo || undefined)
      setStatus({ msg: 'Confirm on device...', type: 'normal' })
      const signature = await sign(txHash, 'stellar', { amount, recipient: recipient.trim(), tx_type: 'SEND' })
      setStatus({ msg: 'Broadcasting...', type: 'normal' })
      const hash = await submitTx(tx, publicKey, signature)
      setLastTxHash(hash)
      setStatus({ msg: 'Sent!', type: 'success' })
      setRecipient(''); setAmount(''); setMemo('')
      setTimeout(refreshBalances, 3000)
    } catch (e: any) {
      setStatus({ msg: e.message || 'Failed', type: 'error' })
    }
    setLoading(false)
  }

  const handleDeposit = async () => {
    if (!amount || isNaN(parseFloat(amount)) || parseFloat(amount) <= 0) { setStatus({ msg: 'Invalid amount', type: 'error' }); return }
    setLoading(true)
    try {
      setStatus({ msg: 'Building deposit...', type: 'normal' })
      const { tx, hash: txHash } = await buildDepositTx(publicKey, amount)
      setStatus({ msg: 'Confirm on device...', type: 'normal' })
      const signature = await sign(txHash, 'stellar', { amount, tx_type: 'DEPOSIT' })
      setStatus({ msg: 'Broadcasting...', type: 'normal' })
      const hash = await submitTx(tx, publicKey, signature)
      setLastTxHash(hash)
      setStatus({ msg: 'Deposited!', type: 'success' })
      setAmount('')
      setTimeout(refreshBalances, 3000)
    } catch (e: any) {
      setStatus({ msg: e.message || 'Failed', type: 'error' })
    }
    setLoading(false)
  }

  const handleWithdraw = async () => {
    if (!amount || isNaN(parseFloat(amount)) || parseFloat(amount) <= 0) { setStatus({ msg: 'Invalid amount', type: 'error' }); return }
    setLoading(true)
    try {
      setStatus({ msg: 'Building withdraw...', type: 'normal' })
      const { tx, hash: txHash } = await buildWithdrawTx(publicKey, amount)
      setStatus({ msg: 'Confirm on device...', type: 'normal' })
      const signature = await sign(txHash, 'stellar', { amount, tx_type: 'WITHDRAW' })
      setStatus({ msg: 'Broadcasting...', type: 'normal' })
      const hash = await submitTx(tx, publicKey, signature)
      setLastTxHash(hash)
      setStatus({ msg: 'Withdrawn!', type: 'success' })
      setAmount('')
      setTimeout(refreshBalances, 3000)
    } catch (e: any) {
      setStatus({ msg: e.message || 'Failed', type: 'error' })
    }
    setLoading(false)
  }

  const handleAddTrustline = async () => {
    setLoading(true)
    try {
      setStatus({ msg: 'Building trustline tx...', type: 'normal' })
      const { tx, hash: txHash } = await buildTrustlineTx(publicKey)
      setStatus({ msg: 'Confirm on device...', type: 'normal' })
      const signature = await sign(txHash, 'stellar', { tx_type: 'TRUST' })
      setStatus({ msg: 'Broadcasting...', type: 'normal' })
      const hash = await submitTx(tx, publicKey, signature)
      setLastTxHash(hash)
      setStatus({ msg: 'Trustline added!', type: 'success' })
      setHasTrustline(true)
    } catch (e: any) {
      setStatus({ msg: e.message || 'Failed', type: 'error' })
    }
    setLoading(false)
  }

  const handleSwap = async () => {
    if (!amount || isNaN(parseFloat(amount)) || parseFloat(amount) <= 0) { setStatus({ msg: 'Invalid amount', type: 'error' }); return }

    // need trustline for USDC
    if (!hasTrustline && swapDirection === 'xlm_to_usdc') {
      setStatus({ msg: 'Need USDC trustline first', type: 'error' })
      return
    }

    setLoading(true)
    try {
      setStatus({ msg: 'Building swap...', type: 'normal' })
      const xlmToUsdc = swapDirection === 'xlm_to_usdc'
      const { tx, hash: txHash } = await buildSwapTx(publicKey, amount, xlmToUsdc)
      setStatus({ msg: 'Confirm on device...', type: 'normal' })
      const signature = await sign(txHash, 'stellar', { amount, tx_type: 'SWAP' })
      setStatus({ msg: 'Executing swap...', type: 'normal' })
      const hash = await submitTx(tx, publicKey, signature)
      setLastTxHash(hash)
      setStatus({ msg: 'Swapped!', type: 'success' })
      setAmount('')
      setTimeout(refreshBalances, 3000)
    } catch (e: any) {
      setStatus({ msg: e.message || 'Failed', type: 'error' })
    }
    setLoading(false)
  }

  return (
    <div className="w-screen h-screen relative">
      <div className="absolute inset-0 z-0">
        <FaultyTerminal scale={1.5} gridMul={[2, 1]} digitSize={1.2} timeScale={0.5} scanlineIntensity={0.5}
          glitchAmount={1} flickerAmount={1} noiseAmp={1} chromaticAberration={0} dither={0} curvature={0.1}
          tint="#fed925" mouseReact mouseStrength={0.5} pageLoadAnimation brightness={0.6} />
      </div>

      <div className="absolute inset-0 z-10 flex items-center justify-center p-4">
        <div className="w-full max-w-md bg-black/80 border border-yellow-500/30 rounded-lg p-6 backdrop-blur-sm">
          <div className="flex justify-between items-center mb-4">
            <h1 className="text-xl font-mono text-yellow-400">HARDWARE WALLET</h1>
            {xlmPrice && (
              <div className="text-right">
                <div className="text-green-400 font-mono text-sm">XLM ${xlmPrice.toFixed(4)}</div>
                <div className="text-green-400/50 text-xs">LIVE</div>
              </div>
            )}
          </div>

          <div className="flex mb-4 border border-yellow-500/30 rounded overflow-hidden">
            {(['basic', 'vault', 'swap'] as Mode[]).map(m => (
              <button key={m} onClick={() => setMode(m)}
                className={`flex-1 py-2 font-mono text-sm ${mode === m ? 'bg-yellow-500/30 text-yellow-400' : 'text-yellow-500/60'}`}>
                {m.toUpperCase()}
              </button>
            ))}
          </div>

          {!serialSupported && <div className="text-red-500 text-sm mb-4 text-center">Web Serial not supported</div>}

          <button onClick={handleConnect} disabled={!serialSupported || loading}
            className="w-full py-3 mb-4 bg-yellow-500/20 border border-yellow-500/50 text-yellow-400 font-mono rounded hover:bg-yellow-500/30 disabled:opacity-50">
            {connected ? 'DISCONNECT' : 'CONNECT WALLET'}
          </button>

          {connected && (
            <>
              <div className="mb-4 p-3 bg-black/50 rounded border border-yellow-500/20">
                <div className="flex justify-between mb-1">
                  <span className="text-yellow-500/60 text-xs">Address</span>
                  <span className="text-yellow-400 font-mono text-xs">{shortAddr(publicKey)}</span>
                </div>
                <div className="flex justify-between mb-1">
                  <span className="text-yellow-500/60 text-xs">Balance</span>
                  <span className="text-yellow-400 font-mono text-sm">{balance}</span>
                </div>
                {xlmPrice && balance !== '-' && (
                  <div className="flex justify-between mb-2">
                    <span className="text-yellow-500/60 text-xs">Value</span>
                    <span className="text-green-400 font-mono text-sm">
                      ${(parseFloat(balance.replace(' XLM', '')) * xlmPrice).toFixed(2)} USD
                    </span>
                  </div>
                )}
                <button onClick={showQr} disabled={loading}
                  className="w-full py-1.5 bg-blue-500/20 border border-blue-500/40 text-blue-400 font-mono text-xs rounded hover:bg-blue-500/30 disabled:opacity-50">
                  📱 SHOW QR ON DEVICE
                </button>
              </div>

              {mode === 'basic' && (
                <div className="space-y-3 mb-4">
                  <input type="text" value={recipient} onChange={e => setRecipient(e.target.value)} placeholder="Recipient address"
                    className="w-full p-2 rounded font-mono text-sm bg-black/50 border border-yellow-500/30 text-yellow-400" />
                  <input type="text" value={amount} onChange={e => setAmount(e.target.value)} placeholder="Amount (XLM)"
                    className="w-full p-2 rounded font-mono text-sm bg-black/50 border border-yellow-500/30 text-yellow-400" />
                  <input type="text" value={memo} onChange={e => setMemo(e.target.value)} placeholder="Memo (optional)"
                    className="w-full p-2 rounded font-mono text-sm bg-black/50 border border-yellow-500/30 text-yellow-400" />
                  <button onClick={handleSend} disabled={loading}
                    className="w-full py-3 bg-yellow-500 text-black font-mono font-bold rounded hover:bg-yellow-400 disabled:opacity-50">
                    {loading ? 'PROCESSING...' : 'SEND'}
                  </button>
                </div>
              )}

              {mode === 'vault' && (
                <div className="space-y-3 mb-4">
                  <div className="p-2 bg-green-500/10 border border-green-500/30 rounded">
                    <div className="text-green-400 text-xs font-mono">POOL: {shortAddr(getVaultAddress())}</div>
                    <div className="text-green-400/60 text-xs font-mono">Balance: {poolBal}</div>
                  </div>
                  <input type="text" value={amount} onChange={e => setAmount(e.target.value)} placeholder="Amount (XLM)"
                    className="w-full p-2 rounded font-mono text-sm bg-black/50 border border-yellow-500/30 text-yellow-400" />
                  <div className="grid grid-cols-2 gap-2">
                    <button onClick={handleDeposit} disabled={loading}
                      className="py-3 bg-green-500/20 border border-green-500/50 text-green-400 font-mono rounded hover:bg-green-500/30 disabled:opacity-50">
                      DEPOSIT
                    </button>
                    <button onClick={handleWithdraw} disabled={loading}
                      className="py-3 bg-red-500/20 border border-red-500/50 text-red-400 font-mono rounded hover:bg-red-500/30 disabled:opacity-50">
                      WITHDRAW
                    </button>
                  </div>
                </div>
              )}

              {mode === 'swap' && (
                <div className="space-y-3 mb-4">
                  <div className="p-3 bg-purple-500/10 border border-purple-500/30 rounded">
                    <div className="text-purple-400 text-xs font-mono">AMM POOL: {reserves.xlm.toFixed(0)} XLM / {reserves.usdc.toFixed(0)} USDC</div>
                    <div className="text-purple-400/60 text-xs font-mono mb-2">Your USDC: {usdcBal}</div>
                    <div className="flex gap-2">
                      <button onClick={() => setSwapDirection('xlm_to_usdc')}
                        className={`flex-1 py-1 text-xs font-mono rounded ${swapDirection === 'xlm_to_usdc' ? 'bg-purple-500/30 text-purple-300' : 'text-purple-500/60'}`}>
                        XLM → USDC
                      </button>
                      <button onClick={() => setSwapDirection('usdc_to_xlm')}
                        className={`flex-1 py-1 text-xs font-mono rounded ${swapDirection === 'usdc_to_xlm' ? 'bg-purple-500/30 text-purple-300' : 'text-purple-500/60'}`}>
                        USDC → XLM
                      </button>
                    </div>
                  </div>

                  {!hasTrustline && (
                    <button onClick={handleAddTrustline} disabled={loading}
                      className="w-full py-2 bg-blue-500/20 border border-blue-500/50 text-blue-400 font-mono text-sm rounded hover:bg-blue-500/30 disabled:opacity-50">
                      ADD USDC TRUSTLINE
                    </button>
                  )}

                  <div>
                    <label className="text-yellow-500/60 text-xs">You pay</label>
                    <input type="text" value={amount} onChange={e => setAmount(e.target.value)}
                      placeholder={swapDirection === 'xlm_to_usdc' ? '0.00 XLM' : '0.00 USDC'}
                      className="w-full p-2 rounded font-mono text-sm bg-black/50 border border-yellow-500/30 text-yellow-400" />
                  </div>
                  <div className="text-center text-yellow-500/60">↓</div>
                  <div>
                    <label className="text-yellow-500/60 text-xs">You receive</label>
                    <div className="w-full p-2 rounded font-mono text-sm bg-black/50 border border-green-500/30 text-green-400">
                      {swapQuote} {swapDirection === 'xlm_to_usdc' ? 'USDC' : 'XLM'}
                    </div>
                  </div>
                  <button onClick={handleSwap} disabled={loading || (!hasTrustline && swapDirection === 'xlm_to_usdc')}
                    className="w-full py-3 bg-purple-500 text-white font-mono font-bold rounded hover:bg-purple-400 disabled:opacity-50">
                    {loading ? 'SWAPPING...' : 'SWAP'}
                  </button>
                  <div className="text-purple-500/40 text-xs text-center">Hardware confirms every swap</div>
                </div>
              )}
            </>
          )}

          <div className={`text-center text-sm font-mono ${status.type === 'error' ? 'text-red-500' : status.type === 'success' ? 'text-green-500' : 'text-yellow-500/60'}`}>
            {status.msg}
            {status.type === 'success' && lastTxHash && (
              <a href={`https://stellar.expert/explorer/testnet/tx/${lastTxHash}`}
                target="_blank" rel="noopener noreferrer"
                className="block text-blue-400 underline text-xs mt-1 hover:text-blue-300">
                View on Explorer
              </a>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}
