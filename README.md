# Gestor de Tareas Descentralizado en Solana (Anchor Framework)

Proyecto final de desarrollo de contratos inteligentes (*Smart Contracts*) en la blockchain de **Solana**, construido con el framework **Anchor** en Rust y verificado en **Solana Playground (Playnet)**.

El programa implementa un sistema completo de gestión de tareas (*CRUD* con validación de estado y recuperación de renta) vinculando cuentas de perfil de usuario (`PerfilUsuario`) con cuentas individuales de tareas (`CuentaTarea`).

---

## Información del Despliegue

* **Nombre del Programa:** `gestor_tareas_v2`
* **Program ID:** `92F76DR9XU1MfpjJuM9GPtRV7pfE47rYTm7YEbdGwa8R`
* **Red de Despliegue:** Solana Playnet (Solana Playground)
* **Wallet Autoridad / Despliegue:** `yawA89U65vtpDZ6tRuKYyTKAVTSSJbUChoBEbubQ3GT`

---

## Arquitectura e Instrucciones del Contrato (`programa/lib.rs`)

El contrato define dos estructuras de datos almacenadas *on-chain* y cuatro instrucciones principales:

1. **`inicializar_perfil(nombre: String)`**
   * Crea e inicializa la cuenta `PerfilUsuario` vinculada a la llave pública del autor.
   * Inicializa los contadores `total_tareas` y `tareas_completadas` en `0`.
2. **`crear_tarea(titulo: String, descripcion: String)`**
   * Valida mediante `has_one = autor` que el perfil pertenezca al firmante.
   * Crea una nueva cuenta `CuentaTarea` asociada al `PerfilUsuario`, asigna su identificador secuencial (`id`), establece `completada = false` e incrementa el contador `total_tareas` del perfil.
3. **`alternar_estado()`**
   * Verifica la propiedad de la tarea y su vínculo con el perfil (`has_one = autor`, `has_one = perfil`).
   * Invierte el estado booleano `completada` y actualiza el contador `tareas_completadas` en la cuenta del perfil.
4. **`eliminar_tarea()`**
   * **Regla de negocio:** Valida mediante `require!(ctx.accounts.tarea.completada, ErrorTarea::TareaNoCompletada)` que la tarea haya sido marcada como completada previamente.
   * Ejecuta la directiva `close = autor`, eliminando la cuenta de la blockchain y devolviendo los *lamports* de renta (*rent-exemption*) a la wallet del autor.

---

## Evidencia de Ejecución *On-Chain*

Las pruebas automatizadas (`tests/anchor.test.ts`) ejecutaron el ciclo de vida completo del contrato en Playnet con resultado exitoso (`1 passing` en 110 ms):

| Paso | Instrucción Ejecutada | Firma de Transacción (Tx Hash) | Resultado |
| :--- | :--- | :--- | :--- |
| **1** | `inicializar_perfil` | `3xD6Vpj5CVUMa4PhpeZDR9o1eVUKhPbFY6xxTKrUwz7ai7Pp5VwZJ3mQzbQf9xjZnWiurf5yZPZ6LssoVEVorT5t` | Perfil creado |
| **2** | `crear_tarea` (Tarea #0) | `2uFdVdgndpNciso7CsYehWQjgF6zXWyTWkSPeskWDH5QRoqpupKPDpK5s4nkDEFyhG8VcBL6eZZuCUiwrLsfxVjN` | Tarea vinculada |
| **3** | `alternar_estado` | `2SJfdGbb7hCcJ3aLXAtZ7XdhZ7rKJY5yFvAUBksc12epuLozJ4xyG2Lb1EvMAPHpowPMhGbrDdGHeDNxwnK757WV` | Marcada completada |
| **4** | `eliminar_tarea` | `66VYPJswsMRfH5Uyv65tUpc2ZPUZbyG7cBzxLUFTC1echc5nk7VKwtN8re7ukAKQZUFGWPrb4Vvat8kZXvHwuWM` | Cuenta cerrada y renta recuperada |

### Captura de Verificación en Solana Playground
![Evidencia de ejecución en Solana Playground](evidencias/ejecucion_exitosa.png)

---

## Cómo reproducir las pruebas

1. Abrir [Solana Playground](https://beta.solpg.io/) y crear un proyecto **Anchor (Rust)**.
2. Copiar el contenido de `programa/lib.rs` en `src/lib.rs` y sincronizar el `declare_id!` con el Program ID generado en la pestaña *Build & Deploy*.
3. Ejecutar **Build** y **Deploy**.
4. Copiar el contenido de `tests/anchor.test.ts` en `tests/anchor.test.ts` y presionar **Test**.
