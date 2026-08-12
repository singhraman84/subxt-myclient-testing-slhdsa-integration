//! Standalone SLH-DSA all variants round-trip test.

use std::str::FromStr;
//mod helpers;

use subxt::dynamic::Value;
use subxt::utils::AccountId32;
use subxt::{OnlineClient, PolkadotConfig};

use subxt_signer::slh_dsa_shake_192f::SlhDsaShake192fSigner;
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

    let slhshake192f_signer = SlhDsaShake192fSigner::from_seed(SLH_SEED);
    let slhslhshake192f_account: AccountId32 = slhshake192f_signer.account_id();
    

    println!("Alice account:   {alice_account}");
    println!("SLH-DSA shake_192f account: {slhslhshake192f_account}");

    //  Key sizes (fixed per FIPS 205 parameter set) 
    let sample_sigslhshake192f = slhshake192f_signer.sign(b"size probe");
    println!("\nPublic key size shake192f: {} bytes", sample_sigslhshake192f.public.len());
    println!("Signature size Slhshake192f:  {} bytes", sample_sigslhshake192f.signature.len());


 
    //  Step 1: fund the SLH-DSA account from Alice 
    println!("\n=== Step 1: fund SLH-DSA shake192f account from Alice ===");
    let fundslhshake192f_call = subxt::dynamic::tx(
        "Balances",
        "transfer_keep_alive",
        vec![
            Value::unnamed_variant("Id", [Value::from_bytes(slhslhshake192f_account.0.to_vec())]),
            Value::u128(FUND_AMOUNT),
        ],
    );

    let fundslhshake192f_result = api
        .tx()
        .sign_and_submit_then_watch_default(&fundslhshake192f_call, &alice)
        .await?
        .wait_for_finalized_success()
        .await?;
    println!("Funded OK shake192f. Extrinsic hash: {:?}", fundslhshake192f_result.extrinsic_hash());
    
  
    

    // Step 2: build + sign the return transfer (SLH-DSA -> Alice) 
    println!("\n=== Step 2: build + sign SLH-DSA shake192f-> Alice transfer ===");
    let returnslhshake192f_call = subxt::dynamic::tx(
        "Balances",
        "transfer_keep_alive",
        vec![
            Value::unnamed_variant("Id", [Value::from_bytes(alice_account.0.to_vec())]),
            Value::u128(RETURN_AMOUNT),
        ],
    );

    let signedslhshake192f_tx = api
        .tx()
        .create_signed(&returnslhshake192f_call, &slhshake192f_signer, Default::default())
        .await?;


/*
    // Step 3A: dump the raw extrinsic BEFORE submitting: ONLY FOR TROUBLESHOOTING
    let ext_bytes = signed_tx.encoded();
    println!("\n=== Step 3A: raw extrinsic dump ===");
    println!("Extrinsic size: {} bytes", ext_bytes.len());
    println!("Hex:\n0x{}", hex::encode(ext_bytes));
*/
    // Step 3: submit 
    println!("\n=== Step 3: submitting Slh shake 192f ===");
    match signedslhshake192f_tx.submit_and_watch().await {
        Ok(progress) => match progress.wait_for_finalized_success().await {
            Ok(events) => println!("SUCCESS. Extrinsic hash shake192f: {:?}", events.extrinsic_hash()),
            Err(e) => println!("FAILED during finalization shake192f: {e:?}"),
        },
        Err(e) => println!("FAILED to submit: {e:?}"),
    }
    
    
   

    Ok(())
}

