//! Standalone SLH-DSA all variants round-trip test.

use std::str::FromStr;
//mod helpers;

use subxt::dynamic::Value;
use subxt::utils::AccountId32;
use subxt::{OnlineClient, PolkadotConfig};

use subxt_signer::slh_dsa_shake_128s::SlhDsaShake128sSigner;
use subxt_signer::sr25519::Keypair as Sr25519Keypair;
use subxt_signer::SecretUri;

const NODE_URL: &str = "ws://127.0.0.1:9944";
const SLH_SEED: [u8; 32] = *b"12345678901234567890123456789012";
const FUND_AMOUNT: u128 = 5_000_000_000_000; // 5 units — covers SLH-DSA-sized fees
const RETURN_AMOUNT: u128 = 1_000_000_000_000; // 1 unit sent back to Alice

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = OnlineClient::<PolkadotConfig>::from_url(NODE_URL).await?;
    println!("Connected to {NODE_URL}\n");

    //  Accounts 
    let alice = Sr25519Keypair::from_uri(&SecretUri::from_str("//Alice")?)?;
    let alice_account: AccountId32 = alice.public_key().into();

    let slhshake128s_signer = SlhDsaShake128sSigner::from_seed(SLH_SEED);
    let slhslhshake128s_account: AccountId32 = slhshake128s_signer.account_id();
    

    println!("Alice account:   {alice_account}");
    println!("SLH-DSA shake_128s account: {slhslhshake128s_account}");

    //  Key sizes (fixed per FIPS 205 parameter set) 
    let sample_sigslhshake128s = slhshake128s_signer.sign(b"size probe");
    println!("\nPublic key size shake128s: {} bytes", sample_sigslhshake128s.public.len());
    println!("Signature size Slhshake128s:  {} bytes", sample_sigslhshake128s.signature.len());


 
    //  Step 1: fund the SLH-DSA account from Alice 
    println!("\n=== Step 1: fund SLH-DSA shake128s account from Alice ===");
    let fundslhshake128s_call = subxt::dynamic::tx(
        "Balances",
        "transfer_keep_alive",
        vec![
            Value::unnamed_variant("Id", [Value::from_bytes(slhslhshake128s_account.0.to_vec())]),
            Value::u128(FUND_AMOUNT),
        ],
    );

    let fundslhshake128s_result = api
        .tx()
        .sign_and_submit_then_watch_default(&fundslhshake128s_call, &alice)
        .await?
        .wait_for_finalized_success()
        .await?;
    println!("Funded OK shake128s. Extrinsic hash: {:?}", fundslhshake128s_result.extrinsic_hash());
    
  
    

    // Step 2: build + sign the return transfer (SLH-DSA -> Alice) 
    println!("\n=== Step 2: build + sign SLH-DSA shake128s-> Alice transfer ===");
    let returnslhshake128s_call = subxt::dynamic::tx(
        "Balances",
        "transfer_keep_alive",
        vec![
            Value::unnamed_variant("Id", [Value::from_bytes(alice_account.0.to_vec())]),
            Value::u128(RETURN_AMOUNT),
        ],
    );

    let signedslhshake128s_tx = api
        .tx()
        .create_signed(&returnslhshake128s_call, &slhshake128s_signer, Default::default())
        .await?;


/*
    // Step 3A: dump the raw extrinsic BEFORE submitting: ONLY FOR TROUBLESHOOTING
    let ext_bytes = signed_tx.encoded();
    println!("\n=== Step 3A: raw extrinsic dump ===");
    println!("Extrinsic size: {} bytes", ext_bytes.len());
    println!("Hex:\n0x{}", hex::encode(ext_bytes));
*/
    // Step 3: submit 
    println!("\n=== Step 3: submitting Slh shake 128s ===");
    match signedslhshake128s_tx.submit_and_watch().await {
        Ok(progress) => match progress.wait_for_finalized_success().await {
            Ok(events) => println!("SUCCESS. Extrinsic hash shake128s: {:?}", events.extrinsic_hash()),
            Err(e) => println!("FAILED during finalization shake128s: {e:?}"),
        },
        Err(e) => println!("FAILED to submit: {e:?}"),
    }
    
    
   

    Ok(())
}

