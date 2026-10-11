# Subxt SLH-DSA Client (for integration testing by round-trip transaction)
This is a small Rust client built using Subxt to interact with a Substrate-based chain. The main goal of this project is to test the transaction signing using SLH-DSA.

Contact: Raman Singh, Raman.Singh@ieee.org or Raman.Singh@uws.ac.uk

## ⚡ Quickstart
This repo is part of a four-component experiment. Component 1 is Polkadot-sdk-slh, which is a modular blockchain development framework for building scalable, interoperable, and customizable Web3 networks powered by Substrate and Polkadot. I have modified this framework to add the Falcon DSA. The second component is Polkadot-sdk-solochain-template. It is a starter template in the Polkadot SDK for building an independent, standalone blockchain (solochain) with customizable runtime logic, networking, and consensus features. I have added the Falcon 512 in the solochain template, which is available as a repo Polkadot-sdk-solochain-template-slhdsa (https://github.com/singhraman84/polkadot-sdk-solochain-template-slhdsa). The solochain template is used to run the Blockchain node using the modified Polkadot-sdk. 
The third component is the Subxt library, which is a Rust library for interacting with Substrate- and Polkadot-based blockchains through type-safe APIs, enabling developers to query chain data and submit transactions programmatically. The signer of Falcon512 and Falcon1024 is added in addition to Dilithium, ecdsa and sr25519. The repo is available at (https://github.com/singhraman84/subxt-slhdsa). Finally, the fourth component is a custom client written to use the modified Subxt library and can interact with the node created by the modified solochain template. The custom subxt client can be found at (https://github.com/singhraman84/subxt-myclient-testing-slhdsa-integration). 

subxt-myclient-testing-slhdsa-integration --------------> Subxt-slhdsa -------------> polkadot-sdk-solochain-template-slh-dsa ------------> Polkadot-sdk-slhdsa (branch = main)


## Experiment Summary and How to Run

The main aim of the experiment is to investigate the usage of all 12 variants of SLH-DSA in the Substrate Blockchain. A user account Alice is first created. A second account for a variant of SLh-DSA is also created. Alice account is funded with an amount and a transfered is made to the SLH-DSA account. After that a return transfer from SLH-DSA account is created using SLH-DSA variant signing. 

## How to Run
**Step 1: Run the Blockchain node using the modified Solochain node**
Clone the polkadot-sdk-solochain-template-slhdsa repo and run the commands:

- **Clone the repo:**
https://github.com/singhraman84/polkadot-sdk-solochain-template-slhdsa

- **Build:**
cargo build --release

- **Run the node:**
./target/release/solochain-template-node --dev

There is no need to clone polkadot-sdk-slhdsa because the solochain-template will access the required dependency from GitHub directly. 

**Step 2: Explore the running node data using Polkadot.js.org**
Open a web browser and browse the website: https://polkadot.js.org/apps. Now configure the custom endpoint with 127.0.0.1:9944, which will read the local node's metadata and display all statistics, including blocks, inside the browser for easy viewing and navigation. 

- Navigate to Polkadot/Substrate Portal in your web browser.
- Click the Network Selector dropdown in the top-left corner.
- Scroll down to the Development section.
- Select Local Node (ws://127.0.0.1:9944) and click Switch.



**Step 3: Run the experiments using the custom Subxt client**
Clone the Subxt-myclient-testing-slhdsa-integration repo and run the commands. 

- **Clone the repo:**
git clone https://github.com/singhraman84/subxt-myclient-testing-slhdsa-integration

Three files: solochain_metadata.scale, chain.rs and chain_readable.rs are running node-specific and should be replaced by newly created files for your specific running node.

- **Generate the running node-related metadata required to run the client**
Generate metadata (You should have subxt-cli installed):

_subxt metadata --url ws://127.0.0.1:9944 > solochain_metadata.scale_

- **Create the chain.rs and chain_readable.rs inside the /src folder. **

_subxt codegen --url ws://127.0.0.1:9944 > src/chain.rs_

_cp src/chain.rs src/chain_readable.rs_

_rustfmt src/chain_readable.rs_

- **Build:**
cargo build --release

**Run the client: There are 12 variants, choose your varaint to sign the transaction:**

- **For SLH-DSA SHA2-128s:**

_cargo run --release --bin sha128s_ 

- **For SLH-DSA SHA2-128f:**

_cargo run --release --bin sha128f_ 

- **For SLH-DSA SHA2-192s:**

_cargo run --release --bin sha192s_ 

- **For SLH-DSA SHA2-192f:**

_cargo run --release --bin sha192f_ 

- **For SLH-DSA SHA2-256s:**

_cargo run --release --bin sha256s_ 

- **For SLH-DSA SHA2-256f:**

_cargo run --release --bin sha256f_ 

- **For SLH-DSA SHAKE-128s:**
_cargo run --release --bin shake128s_ 

- **For SLH-DSA SHAKE-128f:**

_cargo run --release --bin shake128f_ 

- **For SLH-DSA SHAKE-192s:**

_cargo run --release --bin shake192s_ 

- **For SLH-DSA SHAKE-192f:**

_cargo run --release --bin shake192f_ 

- **For SLH-DSA SHAKE-256s:**

_cargo run --release --bin shake256s_ 

- **For SLH-DSA SHAKE-256f:**

_cargo run --release --bin shake256f_ 


This will use the modified subxt library (from my GitHub repo) and submit extrisnsics signed using sr25519, ecdsa, and all 12 variants of SLH-DSA and submit them to the running solochain. 

**Step 4: Explore the blocks and transactions in a web browser**
Again, visit the web browser that you configured in step 2. You should see the number of blocks generated, and on the right side, you will see a list of all transactions. Now, explore the transactions, specifically transfer-related ones, and note the account IDs which are associated with user accounts that used various variants of SLH-DSA. 
