//! Standalone SLH-DSA all variants round-trip test.

use std::str::FromStr;
//mod helpers;

use subxt::dynamic::Value;
use subxt::utils::AccountId32;
use subxt::{OnlineClient, PolkadotConfig};

use subxt_signer::slh_dsa_sha2_128s::SlhDsaSha2128sSigner;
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

    let slhsha2128s_signer = SlhDsaSha2128sSigner::from_seed(SLH_SEED);
    let slhslhsha2128s_account: AccountId32 = slhsha2128s_signer.account_id();
    

    println!("Alice account:   {alice_account}");
    println!("SLH-DSA Sha2_128s account: {slhslhsha2128s_account}");

    //  Key sizes (fixed per FIPS 205 parameter set) 
    let sample_sigslhsha2128s = slhsha2128s_signer.sign(b"size probe");
    println!("\nPublic key size Sha2128s: {} bytes", sample_sigslhsha2128s.public.len());
    println!("Signature size Slhsha2128s:  {} bytes", sample_sigslhsha2128s.signature.len());


 
    //  Step 1: fund the SLH-DSA account from Alice 
    println!("\n=== Step 1: fund SLH-DSA Sha2128s account from Alice ===");
    let fundslhsha2128s_call = subxt::dynamic::tx(
        "Balances",
        "transfer_keep_alive",
        vec![
            Value::unnamed_variant("Id", [Value::from_bytes(slhslhsha2128s_account.0.to_vec())]),
            Value::u128(FUND_AMOUNT),
        ],
    );

    let fundslhsha2128s_result = api
        .tx()
        .sign_and_submit_then_watch_default(&fundslhsha2128s_call, &alice)
        .await?
        .wait_for_finalized_success()
        .await?;
    println!("Funded OK Sha2128s. Extrinsic hash: {:?}", fundslhsha2128s_result.extrinsic_hash());
    
  
    

    // Step 2: build + sign the return transfer (SLH-DSA -> Alice) 
    println!("\n=== Step 2: build + sign SLH-DSA Sha2128s-> Alice transfer ===");
    let returnslhsha2128s_call = subxt::dynamic::tx(
        "Balances",
        "transfer_keep_alive",
        vec![
            Value::unnamed_variant("Id", [Value::from_bytes(alice_account.0.to_vec())]),
            Value::u128(RETURN_AMOUNT),
        ],
    );

    let signedslhsha2128s_tx = api
        .tx()
        .create_signed(&returnslhsha2128s_call, &slhsha2128s_signer, Default::default())
        .await?;


/*
    // Step 3A: dump the raw extrinsic BEFORE submitting: ONLY FOR TROUBLESHOOTING
    let ext_bytes = signed_tx.encoded();
    println!("\n=== Step 3A: raw extrinsic dump ===");
    println!("Extrinsic size: {} bytes", ext_bytes.len());
    println!("Hex:\n0x{}", hex::encode(ext_bytes));
*/
    // Step 3: submit 
    println!("\n=== Step 3: submitting Slh SHA2 128s ===");
    match signedslhsha2128s_tx.submit_and_watch().await {
        Ok(progress) => match progress.wait_for_finalized_success().await {
            Ok(events) => println!("SUCCESS. Extrinsic hash Sha2128s: {:?}", events.extrinsic_hash()),
            Err(e) => println!("FAILED during finalization Sha2128s: {e:?}"),
        },
        Err(e) => println!("FAILED to submit: {e:?}"),
    }
    
    
   

    Ok(())
}

