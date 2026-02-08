import * as StellarSdk from '@stellar/stellar-sdk'

const HORIZON_URL = 'https://horizon-testnet.stellar.org'
const SOROBAN_URL = 'https://soroban-testnet.stellar.org'
const NETWORK = StellarSdk.Networks.TESTNET
const CONTRACT_ID = 'CDYDCB3JUK4HJD6THDCSYYQWOBHI52KTIEJHJYK225AUSWXY4VXCHTYC'
const XLM_SAC = 'CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC'
const USDC_SAC = 'CCVXJWLN5SC2FMVZWQNBG4ZECAMCYWGEFLOR2MTWKZXV4OJLIWU4SSHL'
const USDC_ISSUER = 'GDZXL3O4S2PKLFVNX4WATTJSMYW2Y2ZGTNDKGFYA6AVTZ4WBIYC4KTK6'

const horizon = new StellarSdk.Horizon.Server(HORIZON_URL)
const soroban = new StellarSdk.SorobanRpc.Server(SOROBAN_URL)

export async function getVaultBalance(): Promise<string> {
  try {
    const account = await horizon.loadAccount(CONTRACT_ID)
    const native = account.balances.find((b: any) => b.asset_type === 'native')
    return native ? native.balance : '0'
  } catch (e: any) {
    if (e.response?.status === 404) return '0'
    throw e
  }
}

export async function getPoolReserves(): Promise<{ xlm: string; usdc: string }> {
  try {
    // try to get from contract balances
    const acc = await horizon.loadAccount(CONTRACT_ID).catch(() => null)
    if (acc) {
      const native = acc.balances.find((b: any) => b.asset_type === 'native')
      const usdc = acc.balances.find((b: any) =>
        b.asset_code === 'USDC' && b.asset_issuer === USDC_ISSUER
      )
      return {
        xlm: native ? native.balance : '1000',
        usdc: usdc ? usdc.balance : '1000'
      }
    }
    return { xlm: '1000', usdc: '1000' }
  } catch {
    return { xlm: '1000', usdc: '1000' }
  }
}

export function getSwapQuote(amountIn: number, xlmToUsdc: boolean, reserveXlm: number, reserveUsdc: number): number {
  if (reserveXlm <= 0 || reserveUsdc <= 0) return 0
  const fee = 0.997
  if (xlmToUsdc) {
    return (amountIn * fee * reserveUsdc) / (reserveXlm + amountIn * fee)
  } else {
    return (amountIn * fee * reserveXlm) / (reserveUsdc + amountIn * fee)
  }
}

// convert amount to i128 for soroban (7 decimals)
function toI128(amount: string): bigint {
  const parts = amount.split('.')
  let whole = parts[0] || '0'
  let decimal = (parts[1] || '').padEnd(7, '0').slice(0, 7)
  return BigInt(whole + decimal)
}

export async function buildSwapTx(
  sourcePublicKey: string,
  amount: string,
  xlmToUsdc: boolean
): Promise<{ tx: StellarSdk.Transaction; hash: string }> {
  const account = await soroban.getAccount(sourcePublicKey)
  const contract = new StellarSdk.Contract(CONTRACT_ID)

  const amountI128 = toI128(amount)
  const minOut = toI128('0') // no slippage protection for demo

  // build contract call
  const call = xlmToUsdc
    ? contract.call('swap_a_for_b',
        StellarSdk.nativeToScVal(amountI128, { type: 'i128' }),
        StellarSdk.nativeToScVal(minOut, { type: 'i128' })
      )
    : contract.call('swap_b_for_a',
        StellarSdk.nativeToScVal(amountI128, { type: 'i128' }),
        StellarSdk.nativeToScVal(minOut, { type: 'i128' })
      )

  let tx = new StellarSdk.TransactionBuilder(account, {
    fee: '100000',
    networkPassphrase: NETWORK
  })
    .addOperation(call)
    .setTimeout(180)
    .build()

  // simulate to get proper footprint
  const simResult = await soroban.simulateTransaction(tx)
  if (StellarSdk.SorobanRpc.Api.isSimulationError(simResult)) {
    throw new Error('Simulation failed: ' + simResult.error)
  }

  tx = StellarSdk.SorobanRpc.assembleTransaction(tx, simResult).build() as StellarSdk.Transaction

  const hashBytes = tx.hash()
  const hash = btoa(String.fromCharCode(...hashBytes))
  return { tx, hash }
}

export async function buildWithdrawTx(
  sourcePublicKey: string,
  amount: string
): Promise<{ tx: StellarSdk.Transaction; hash: string }> {
  const account = await soroban.getAccount(sourcePublicKey)
  const contract = new StellarSdk.Contract(CONTRACT_ID)

  const amountI128 = toI128(amount)

  // withdraw(token_addr, to, amount)
  const call = contract.call('withdraw',
    new StellarSdk.Address(XLM_SAC).toScVal(),
    new StellarSdk.Address(sourcePublicKey).toScVal(),
    StellarSdk.nativeToScVal(amountI128, { type: 'i128' })
  )

  let tx = new StellarSdk.TransactionBuilder(account, {
    fee: '100000',
    networkPassphrase: NETWORK
  })
    .addOperation(call)
    .setTimeout(180)
    .build()

  const simResult = await soroban.simulateTransaction(tx)
  if (StellarSdk.SorobanRpc.Api.isSimulationError(simResult)) {
    throw new Error('Simulation failed: ' + simResult.error)
  }

  tx = StellarSdk.SorobanRpc.assembleTransaction(tx, simResult).build() as StellarSdk.Transaction

  const hashBytes = tx.hash()
  const hash = btoa(String.fromCharCode(...hashBytes))
  return { tx, hash }
}

export async function buildDepositTx(
  sourcePublicKey: string,
  amount: string
): Promise<{ tx: StellarSdk.Transaction; hash: string }> {
  const account = await soroban.getAccount(sourcePublicKey)
  const contract = new StellarSdk.Contract(CONTRACT_ID)

  const amountI128 = toI128(amount)

  // deposit(from, token_addr, amount)
  const call = contract.call('deposit',
    new StellarSdk.Address(sourcePublicKey).toScVal(),
    new StellarSdk.Address(XLM_SAC).toScVal(),
    StellarSdk.nativeToScVal(amountI128, { type: 'i128' })
  )

  let tx = new StellarSdk.TransactionBuilder(account, {
    fee: '100000',
    networkPassphrase: NETWORK
  })
    .addOperation(call)
    .setTimeout(180)
    .build()

  const simResult = await soroban.simulateTransaction(tx)
  if (StellarSdk.SorobanRpc.Api.isSimulationError(simResult)) {
    throw new Error('Simulation failed: ' + simResult.error)
  }

  tx = StellarSdk.SorobanRpc.assembleTransaction(tx, simResult).build() as StellarSdk.Transaction

  const hashBytes = tx.hash()
  const hash = btoa(String.fromCharCode(...hashBytes))
  return { tx, hash }
}

export async function hasUsdcTrustline(publicKey: string): Promise<boolean> {
  try {
    const account = await horizon.loadAccount(publicKey)
    return account.balances.some((b: any) =>
      b.asset_code === 'USDC' && b.asset_issuer === USDC_ISSUER
    )
  } catch {
    return false
  }
}

export async function buildTrustlineTx(sourcePublicKey: string): Promise<{ tx: StellarSdk.Transaction; hash: string }> {
  const account = await horizon.loadAccount(sourcePublicKey)
  const usdc = new StellarSdk.Asset('USDC', USDC_ISSUER)
  const tx = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase: NETWORK
  })
    .addOperation(StellarSdk.Operation.changeTrust({ asset: usdc }))
    .setTimeout(180)
    .build()

  const hashBytes = tx.hash()
  const hash = btoa(String.fromCharCode(...hashBytes))
  return { tx, hash }
}

export function getVaultAddress(): string {
  return CONTRACT_ID
}

export function getUsdcIssuer(): string {
  return USDC_ISSUER
}

export async function getUsdcBalance(publicKey: string): Promise<string> {
  try {
    const account = await horizon.loadAccount(publicKey)
    const usdc = account.balances.find((b: any) =>
      b.asset_code === 'USDC' && b.asset_issuer === USDC_ISSUER
    )
    return usdc ? usdc.balance : '0'
  } catch {
    return '0'
  }
}
