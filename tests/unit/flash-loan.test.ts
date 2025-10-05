import * as anchor from '@project-serum/anchor';
import { Program } from '@project-serum/anchor';
import { PublicKey, SystemProgram } from '@solana/web3.js';
import { expect } from 'chai';
import { FlashLoanIntegration } from '../../target/types/flash_loan_integration';

describe('Flash Loan Integration', () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.FlashLoanIntegration as Program<FlashLoanIntegration>;

  let executor: PublicKey;
  let userTokenAccount: PublicKey;

  before(async () => {
    // Setup executor account
    [executor] = PublicKey.findProgramAddressSync(
      [Buffer.from('flash_loan_executor')],
      program.programId
    );

    // Initialize executor
    await program.methods
      .initializeFlashLoanExecutor(10, 1000000) // 0.1% fee, 1M max loan
      .accounts({
        authority: provider.wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    // Create user token account
    // This would be implemented based on your token setup
  });

  it('should initialize flash loan executor', async () => {
    const executorAccount = await program.account.flashLoanExecutor.fetch(executor);
    expect(executorAccount.authority.toString()).to.equal(provider.wallet.publicKey.toString());
    expect(executorAccount.feePercentage).to.equal(10);
    expect(executorAccount.maxLoanAmount).to.equal(1000000);
  });

  it('should execute flash loan successfully', async () => {
    const strategyData = Buffer.from(JSON.stringify({ type: 'test' }));
    
    const tx = await program.methods
      .executeSolendFlashLoan(1000, strategyData)
      .accounts({
        executor,
        user: provider.wallet.publicKey,
        userTokenAccount,
        lendingMarket: new PublicKey('solend_lending_market'), // Replace with actual
        reserve: new PublicKey('solend_reserve'), // Replace with actual
        solendProgram: new PublicKey('solend_program'), // Replace with actual
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    expect(tx).to.be.a('string');
  });

  it('should reject loan amount exceeding maximum', async () => {
    const strategyData = Buffer.from(JSON.stringify({ type: 'test' }));
    
    try {
      await program.methods
        .executeSolendFlashLoan(2000000, strategyData) // Exceeds max of 1M
        .accounts({
          executor,
          user: provider.wallet.publicKey,
          userTokenAccount,
          lendingMarket: new PublicKey('solend_lending_market'),
          reserve: new PublicKey('solend_reserve'),
          solendProgram: new PublicKey('solend_program'),
          tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .rpc();
      
      expect.fail('Should have thrown loan amount too large error');
    } catch (error) {
      expect(error.toString()).to.include('LoanAmountTooLarge');
    }
  });
});