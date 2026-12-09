//! # gl-platform — a parte que fala com o Windows
//!
//! Tudo o que é específico do sistema operacional fica atrás deste crate. O
//! resto do Guilume nunca chama `GetLogicalDrives` nem sabe o que é
//! `DRIVE_FIXED`: pede [`volumes::listar`] e recebe uma lista de [`Volume`].
//!
//! ## Por que essa separação importa
//!
//! * **Testes**: as regras de "pasta protegida" e a classificação de disco são
//!   testáveis em qualquer máquina; o que depende do Windows é uma casca fina.
//! * **Diagnóstico**: quando o usuário diz "meu pendrive não aparece", o
//!   problema está em um arquivo só.
//! * **Futuro**: uma versão para outro sistema entra aqui, sem tocar no resto.
//!
//! [`Volume`]: gl_core::Volume

#![warn(missing_docs)]
// `unsafe` é permitido em UM arquivo só: `win.rs`, a casca sobre a API do
// Windows. Todo o resto do crate é seguro; a exceção fica marcada para que o
// revisor saiba onde olhar.
#![warn(unsafe_code)]

pub mod abrir;
pub mod paths;
pub mod protected;
pub mod volumes;

pub use volumes::{listar, listar_simulado};

#[cfg(windows)]
#[allow(unsafe_code)] // a casca do Windows é o único lugar com `unsafe`
mod win;
