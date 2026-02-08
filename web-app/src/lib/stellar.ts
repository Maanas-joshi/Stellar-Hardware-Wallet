import * as StellarSdk from '@stellar/stellar-sdk'

const HORIZON_URL = 'https://horizon-testnet.stellar.org'
const NETWORK = StellarSdk.Networks.TESTNET

const server = new StellarSdk.Horizon.Server(HORIZON_URL)

export async function getBalance(publicKey: string): Promise<string> {
  try {
    const account = await server.loadAccount(publicKey)
    const native = account.balances.find(b => b.asset_type === 'native')
    return native ? native.balance : '0'
  } catch (e: any) {
    if (e.response?.status === 404) return '0 (unfunded)'
    throw e
  }
}

export async function buildPaymentTx(
  sourcePublicKey: string,
  destination: string,
  amount: string,
  memo?: string
): Promise<{ tx: StellarSdk.Transaction; hash: string }> {
  const account = await server.loadAccount(sourcePublicKey)

  let builder = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase: NETWORK
  })
    .addOperation(
      StellarSdk.Operation.payment({
        destination,
        asset: StellarSdk.Asset.native(),
        amount
      })
    )
    .setTimeout(180)

  if (memo) {
    builder = builder.addMemo(StellarSdk.Memo.text(memo))
  }

  const tx = builder.build()
  // tx.hash() returns Uint8Array, convert to base64
  const hashBytes = tx.hash()
  const hash = btoa(String.fromCharCode(...hashBytes))

  return { tx, hash }
}

export async function submitTx(
  tx: StellarSdk.Transaction,
  publicKey: string,
  signatureBase64: string
): Promise<string> {
  // browser-compatible base64 decode
  const binaryStr = atob(signatureBase64)
  const sig = new Uint8Array(binaryStr.length)
  for (let i = 0; i < binaryStr.length; i++) {
    sig[i] = binaryStr.charCodeAt(i)
  }

  const hint = StellarSdk.StrKey.decodeEd25519PublicKey(publicKey).slice(-4)

  const decorated = new StellarSdk.xdr.DecoratedSignature({
    hint,
    signature: sig
  })

  tx.signatures.push(decorated)

  const result = await server.submitTransaction(tx)
  return result.hash
}

export function validateAddress(address: string): boolean {
  try {
    StellarSdk.StrKey.decodeEd25519PublicKey(address)
    return true
  } catch {
    return false
  }
}
