use anchor_lang::prelude::*;

declare_id!("92F76DR9XU1MfpjJuM9GPtRV7pfE47rYTm7YEbdGwa8R");

#[program]
pub mod gestor_tareas_v2 {
    use super::*;

    pub fn inicializar_perfil(ctx: Context<InicializarPerfil>, nombre: String) -> Result<()> {
        let perfil = &mut ctx.accounts.perfil;
        perfil.autor = ctx.accounts.autor.key();
        perfil.nombre = nombre;
        perfil.total_tareas = 0;
        perfil.tareas_completadas = 0;
        Ok(())
    }

    pub fn crear_tarea(
        ctx: Context<CrearTarea>,
        titulo: String,
        descripcion: String,
    ) -> Result<()> {
        let perfil = &mut ctx.accounts.perfil;
        let tarea = &mut ctx.accounts.tarea;

        tarea.autor = ctx.accounts.autor.key();
        tarea.perfil = perfil.key();
        tarea.id = perfil.total_tareas;
        tarea.titulo = titulo;
        tarea.descripcion = descripcion;
        tarea.completada = false;

        perfil.total_tareas += 1;
        Ok(())
    }

    pub fn alternar_estado(ctx: Context<ModificarTarea>) -> Result<()> {
        let perfil = &mut ctx.accounts.perfil;
        let tarea = &mut ctx.accounts.tarea;

        tarea.completada = !tarea.completada;
        if tarea.completada {
            perfil.tareas_completadas += 1;
        } else if perfil.tareas_completadas > 0 {
            perfil.tareas_completadas -= 1;
        }
        Ok(())
    }

    pub fn eliminar_tarea(ctx: Context<EliminarTarea>) -> Result<()> {
        require!(ctx.accounts.tarea.completada, ErrorTarea::TareaNoCompletada);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InicializarPerfil<'info> {
    #[account(zero)]
    pub perfil: Account<'info, PerfilUsuario>,
    #[account(mut)]
    pub autor: Signer<'info>,
}

#[derive(Accounts)]
pub struct CrearTarea<'info> {
    #[account(mut, has_one = autor)]
    pub perfil: Account<'info, PerfilUsuario>,
    #[account(zero)]
    pub tarea: Account<'info, CuentaTarea>,
    #[account(mut)]
    pub autor: Signer<'info>,
}

#[derive(Accounts)]
pub struct ModificarTarea<'info> {
    #[account(mut, has_one = autor)]
    pub perfil: Account<'info, PerfilUsuario>,
    #[account(mut, has_one = autor, has_one = perfil)]
    pub tarea: Account<'info, CuentaTarea>,
    pub autor: Signer<'info>,
}

#[derive(Accounts)]
pub struct EliminarTarea<'info> {
    #[account(mut, close = autor, has_one = autor, has_one = perfil)]
    pub tarea: Account<'info, CuentaTarea>,
    #[account(has_one = autor)]
    pub perfil: Account<'info, PerfilUsuario>,
    #[account(mut)]
    pub autor: Signer<'info>,
}

#[account]
pub struct PerfilUsuario {
    pub autor: Pubkey,
    pub nombre: String,
    pub total_tareas: u64,
    pub tareas_completadas: u64,
}

#[account]
pub struct CuentaTarea {
    pub autor: Pubkey,
    pub perfil: Pubkey,
    pub id: u64,
    pub titulo: String,
    pub descripcion: String,
    pub completada: bool,
}

#[error_code]
pub enum ErrorTarea {
    #[msg("Solo se pueden eliminar tareas completadas.")]
    TareaNoCompletada,
}
