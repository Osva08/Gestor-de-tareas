describe("gestor_tareas_v2", () => {
  it("Flujo completo: Perfil, Tarea, Validacion y Cierre de cuenta", async () => {
    const perfilKp = new web3.Keypair();
    const tareaKp = new web3.Keypair();

    const perfilSpace = 8 + 32 + 40 + 8 + 8;
    const tareaSpace = 8 + 32 + 32 + 8 + 60 + 140 + 1;

    const perfilRent = await pg.connection.getMinimumBalanceForRentExemption(perfilSpace);
    const tareaRent = await pg.connection.getMinimumBalanceForRentExemption(tareaSpace);

    // 1. Inicializar Perfil
    const tx1 = await pg.program.methods
      .inicializarPerfil("Diego")
      .accounts({
        perfil: perfilKp.publicKey,
        autor: pg.wallet.publicKey,
      })
      .preInstructions([
        web3.SystemProgram.createAccount({
          fromPubkey: pg.wallet.publicKey,
          newAccountPubkey: perfilKp.publicKey,
          space: perfilSpace,
          lamports: perfilRent,
          programId: pg.program.programId,
        }),
      ])
      .signers([perfilKp])
      .rpc();
    console.log("1. Perfil creado. Tx:", tx1);

    // 2. Crear Tarea vinculada al Perfil
    const tx2 = await pg.program.methods
      .crearTarea("Entregar proyecto Solana", "Validacion de cuentas y cierre en Playnet")
      .accounts({
        perfil: perfilKp.publicKey,
        tarea: tareaKp.publicKey,
        autor: pg.wallet.publicKey,
      })
      .preInstructions([
        web3.SystemProgram.createAccount({
          fromPubkey: pg.wallet.publicKey,
          newAccountPubkey: tareaKp.publicKey,
          space: tareaSpace,
          lamports: tareaRent,
          programId: pg.program.programId,
        }),
      ])
      .signers([tareaKp])
      .rpc();
    console.log("2. Tarea #0 creada. Tx:", tx2);

    // 3. Alternar estado a Completada
    const tx3 = await pg.program.methods
      .alternarEstado()
      .accounts({
        perfil: perfilKp.publicKey,
        tarea: tareaKp.publicKey,
        autor: pg.wallet.publicKey,
      })
      .rpc();
    console.log("3. Tarea completada. Tx:", tx3);

    // 4. Eliminar / Cerrar cuenta y recuperar renta
    const tx4 = await pg.program.methods
      .eliminarTarea()
      .accounts({
        tarea: tareaKp.publicKey,
        perfil: perfilKp.publicKey,
        autor: pg.wallet.publicKey,
      })
      .rpc();
    console.log("4. Cuenta cerrada y renta recuperada. Tx:", tx4);
  });
});
