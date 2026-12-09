//! Progresso da leitura.
//!
//! A pessoa precisa ver que **algo está acontecendo** — uma leitura de 1 TB
//! leva minutos. O progresso é contado em arquivos e bytes, e a interface
//! mostra "412 mil arquivos, 68 GB, em C:\Users\Ana\Vídeos".
//!
//! O que **não** existe: barra de porcentagem antes de saber o total. Prometer
//! 30% e ficar parado é pior do que mostrar o número que cresce.

use std::time::{Duration, Instant};

/// Em que ponto a leitura está.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progresso {
    /// Arquivos já contados.
    pub arquivos: u64,
    /// Pastas já visitadas.
    pub pastas: u64,
    /// Bytes somados.
    pub bytes: u64,
    /// Itens que não puderam ser lidos (permissão, arquivo sumiu).
    pub ignorados: u64,
    /// Pasta de onde saiu o último arquivo lido (para a linha de status).
    ///
    /// É sempre uma pasta que **tem arquivo**: mostrar caminho de pasta do
    /// sistema aqui daria a impressão de que o Guilume está tentando entrar
    /// onde não deve.
    pub pasta_atual: String,

    /// O que está sendo medido agora, quando a varredura principal já acabou.
    ///
    /// A medição das pastas barradas acontece depois: `C:\Windows` sozinho tem
    /// dezenas de milhares de arquivos. Sem esta linha, a barra de progresso
    /// fica parada no número final por minutos — e barra parada parece
    /// travamento, que foi exatamente o que confundiu no `retrato`.
    ///
    /// Vazio quando não há nada sendo medido.
    pub medindo: String,
}

impl Progresso {
    /// Texto curto para a barra de status.
    ///
    /// `"412.847 arquivos · 68,4 GB · C:\Users\Ana\Vídeos"`
    pub fn resumo(&self) -> String {
        let mut partes = vec![
            format!("{} arquivos", milhar(self.arquivos)),
            gl_core::size::format_size(self.bytes),
        ];
        if !self.pasta_atual.is_empty() {
            partes.push(self.pasta_atual.clone());
        }
        if self.ignorados > 0 {
            partes.push(format!("{} sem acesso", milhar(self.ignorados)));
        }
        partes.join(" · ")
    }

    /// Só os números, sem o caminho da pasta.
    ///
    /// É o que a linha de comando usa a cada 5 segundos: caminho no meio de
    /// uma lista de números não ajuda a ler o andamento, e ainda quebra a
    /// linha quando é longo.
    pub fn resumo_curto(&self) -> String {
        if !self.medindo.is_empty() {
            return format!("medindo o que ficou de fora: {}", self.medindo);
        }
        let mut partes = vec![
            format!("{} arquivos", milhar(self.arquivos)),
            gl_core::size::format_size(self.bytes),
        ];
        if self.ignorados > 0 {
            partes.push(format!("{} sem acesso", milhar(self.ignorados)));
        }
        partes.join(" · ")
    }

    /// Velocidade média em arquivos por segundo.
    pub fn arquivos_por_segundo(&self, decorrido: Duration) -> u64 {
        let s = decorrido.as_secs_f64();
        if s <= 0.0 {
            return 0;
        }
        (self.arquivos as f64 / s) as u64
    }
}

fn milhar(n: u64) -> String {
    let texto = n.to_string();
    let mut saida = String::with_capacity(texto.len() + texto.len() / 3);
    for (i, c) in texto.chars().enumerate() {
        if i > 0 && (texto.len() - i) % 3 == 0 {
            saida.push('.');
        }
        saida.push(c);
    }
    saida
}

/// Relógio que decide quando avisar a interface.
///
/// Avisar a cada arquivo seria absurdo (milhões de eventos por minuto);
/// avisar a cada 200 ms é o que o olho percebe como contínuo.
pub struct RelogioDeAviso {
    intervalo: Duration,
    ultimo: Instant,
}

impl RelogioDeAviso {
    /// Aviso a cada `intervalo`.
    pub fn novo(intervalo: Duration) -> Self {
        Self {
            intervalo,
            ultimo: Instant::now(),
        }
    }

    /// Aviso a cada 200 ms (padrão).
    pub fn padrao() -> Self {
        Self::novo(Duration::from_millis(200))
    }

    /// `true` quando já passou tempo suficiente desde o último aviso.
    pub fn deve_avisar(&mut self) -> bool {
        if self.ultimo.elapsed() >= self.intervalo {
            self.ultimo = Instant::now();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumo_mostra_numeros_e_pasta() {
        let p = Progresso {
            arquivos: 412_847,
            pastas: 8_120,
            bytes: 68_400_000_000,
            ignorados: 3,
            pasta_atual: r"C:\Users\Ana\Vídeos".into(),
            ..Default::default()
        };
        let texto = p.resumo();
        assert!(texto.contains("412.847 arquivos"));
        assert!(texto.contains("68,4 GB"));
        assert!(texto.contains("Vídeos"));
        assert!(texto.contains("3 sem acesso"));
    }

    #[test]
    fn resumo_curto_nao_leva_caminho() {
        let p = Progresso {
            arquivos: 1_500,
            bytes: 2_000_000,
            ignorados: 2,
            pasta_atual: r"C:\Users\Ana\Vídeos".into(),
            ..Default::default()
        };
        let texto = p.resumo_curto();
        assert!(texto.contains("1.500 arquivos"));
        assert!(texto.contains("2 MB"));
        assert!(!texto.contains("Vídeos"));
    }

    #[test]
    fn resumo_sem_pasta_nao_deixa_separador_sobrando() {
        let p = Progresso::default();
        assert_eq!(p.resumo(), "0 arquivos · 0 B");
    }

    #[test]
    fn separa_milhares_em_portugues() {
        assert_eq!(milhar(0), "0");
        assert_eq!(milhar(999), "999");
        assert_eq!(milhar(1000), "1.000");
        assert_eq!(milhar(1_234_567), "1.234.567");
    }

    #[test]
    fn velocidade_e_zero_sem_tempo() {
        let p = Progresso {
            arquivos: 100,
            ..Default::default()
        };
        assert_eq!(p.arquivos_por_segundo(Duration::ZERO), 0);
        assert_eq!(p.arquivos_por_segundo(Duration::from_secs(2)), 50);
    }

    #[test]
    fn relogio_nao_avisa_duas_vezes_seguidas() {
        let mut r = RelogioDeAviso::novo(Duration::from_millis(50));
        std::thread::sleep(Duration::from_millis(60));
        assert!(r.deve_avisar());
        assert!(!r.deve_avisar());
    }

    #[test]
    fn relogio_com_intervalo_zero_avisa_sempre() {
        // É o que os testes usam para receber todos os avisos.
        let mut r = RelogioDeAviso::novo(Duration::ZERO);
        assert!(r.deve_avisar());
        assert!(r.deve_avisar());
    }
}
