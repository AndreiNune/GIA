//! Gravação e leitura dos discos conhecidos.

use crate::Db;
use gl_core::{FileSystem, Result, Volume, VolumeId, VolumeKind};
use rusqlite::{params, Row};

impl Db {
    /// Grava (ou atualiza) os discos listados e marca como offline os que
    /// sumiram.
    ///
    /// A chave é a letra: `C:` hoje é o mesmo disco de ontem na imensa maioria
    /// dos casos, e é o que a pessoa reconhece. Desconectar um pendrive não
    /// apaga o histórico dele — só marca `online = false`.
    pub fn salvar_volumes(&mut self, volumes: &[Volume]) -> Result<()> {
        let tx = self.conn_tx()?;

        // Tudo o que não aparecer nesta leitura fica marcado como desconectado.
        tx.execute("UPDATE volumes SET online = 0", [])
            .map_err(erro)?;

        for v in volumes {
            tx.execute(
                "INSERT INTO volumes (letra, rotulo, tipo, filesystem, total, livre, online, visto_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, strftime('%s','now'))
                 ON CONFLICT(letra) DO UPDATE SET
                    rotulo     = excluded.rotulo,
                    tipo       = excluded.tipo,
                    filesystem = excluded.filesystem,
                    total      = excluded.total,
                    livre      = excluded.livre,
                    online     = 1,
                    visto_em   = excluded.visto_em",
                params![
                    v.letra,
                    v.rotulo,
                    tipo_para_texto(v.kind),
                    fs_para_texto(v.filesystem),
                    v.total as i64,
                    v.livre as i64,
                ],
            )
            .map_err(erro)?;
        }

        tx.commit().map_err(erro)?;
        Ok(())
    }

    /// Todos os discos conhecidos, na ordem das letras (C:, D:, E:…).
    pub fn volumes(&self) -> Result<Vec<Volume>> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, letra, rotulo, tipo, filesystem, total, livre, online
                 FROM volumes
                 ORDER BY letra",
            )
            .map_err(erro)?;

        let resultado = stmt.query_map([], linha_para_volume)
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro);
        resultado
    }

    /// Quando o tamanho e o espaço livre deste disco foram medidos, em
    /// segundos desde 1970. `None` quando o disco não está no banco.
    ///
    /// ## Por que isto importa
    ///
    /// O espaço livre muda a cada arquivo gravado. Um "3 GB livres" medido há
    /// duas semanas e mostrado sem data é pior que não mostrar: a pessoa
    /// acredita no número e decide com ele. Com a data, o número vira
    /// informação — "3,2 GB livres, medido há 14 dias".
    pub fn quando_foi_medido(&self, letra: &str) -> Result<Option<i64>> {
        let mut stmt = self
            .conn()
            .prepare("SELECT visto_em FROM volumes WHERE letra = ?1")
            .map_err(erro)?;
        let mut linhas = stmt.query_map([letra], |r| r.get::<_, i64>(0)).map_err(erro)?;
        match linhas.next() {
            Some(Ok(v)) => Ok(Some(v)),
            Some(Err(e)) => Err(erro(e)),
            None => Ok(None),
        }
    }

    /// Um disco pela letra (`"C:"`).
    pub fn volume_por_letra(&self, letra: &str) -> Result<Option<Volume>> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, letra, rotulo, tipo, filesystem, total, livre, online
                 FROM volumes WHERE letra = ?1",
            )
            .map_err(erro)?;

        let mut linhas = stmt.query_map([letra], linha_para_volume).map_err(erro)?;

        match linhas.next() {
            Some(Ok(v)) => Ok(Some(v)),
            Some(Err(e)) => Err(erro(e)),
            None => Ok(None),
        }
    }

    fn conn_tx(&mut self) -> Result<rusqlite::Transaction<'_>> {
        self.conn_raw().transaction().map_err(erro)
    }
}

fn linha_para_volume(r: &Row<'_>) -> rusqlite::Result<Volume> {
    let tipo: String = r.get(3)?;
    let filesystem: String = r.get(4)?;
    Ok(Volume {
        id: VolumeId(r.get(0)?),
        letra: r.get(1)?,
        rotulo: r.get(2)?,
        kind: tipo_de_texto(&tipo),
        filesystem: fs_de_texto(&filesystem),
        total: r.get::<_, i64>(5)? as u64,
        livre: r.get::<_, i64>(6)? as u64,
        online: r.get::<_, i32>(7)? != 0,
    })
}

fn tipo_para_texto(kind: VolumeKind) -> &'static str {
    match kind {
        VolumeKind::Interno => "interno",
        VolumeKind::Externo => "externo",
        VolumeKind::Removivel => "removivel",
        VolumeKind::Rede => "rede",
        VolumeKind::Desconhecido => "desconhecido",
    }
}

fn tipo_de_texto(texto: &str) -> VolumeKind {
    match texto {
        "interno" => VolumeKind::Interno,
        "externo" => VolumeKind::Externo,
        "removivel" => VolumeKind::Removivel,
        "rede" => VolumeKind::Rede,
        _ => VolumeKind::Desconhecido,
    }
}

fn fs_para_texto(fs: FileSystem) -> &'static str {
    match fs {
        FileSystem::Ntfs => "ntfs",
        FileSystem::Fat => "fat",
        FileSystem::ReFs => "refs",
        FileSystem::Outro => "outro",
    }
}

fn fs_de_texto(texto: &str) -> FileSystem {
    match texto {
        "ntfs" => FileSystem::Ntfs,
        "fat" => FileSystem::Fat,
        "refs" => FileSystem::ReFs,
        _ => FileSystem::Outro,
    }
}

fn erro(e: rusqlite::Error) -> gl_core::Error {
    gl_core::Error::Storage(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Db {
        Db::em_memoria().unwrap()
    }

    #[test]
    fn grava_e_le_os_discos() {
        let mut db = db();
        db.salvar_volumes(&gl_platform::listar_simulado()).unwrap();

        let volumes = db.volumes().unwrap();
        assert_eq!(volumes.len(), 3);
        assert!(volumes.iter().any(|v| v.letra == "C:"));
    }

    #[test]
    fn disco_desconectado_continua_no_historico_mas_marcado() {
        let mut db = db();
        db.salvar_volumes(&gl_platform::listar_simulado()).unwrap();

        // Nova leitura em que o pendrive sumiu.
        let sem_pendrive: Vec<_> = gl_platform::listar_simulado()
            .into_iter()
            .filter(|v| v.letra != "E:")
            .collect();
        db.salvar_volumes(&sem_pendrive).unwrap();

        let volumes = db.volumes().unwrap();
        assert_eq!(volumes.len(), 3, "o histórico não pode encolher");
        let e = volumes.iter().find(|v| v.letra == "E:").unwrap();
        assert!(!e.online, "pendrive removido deve ficar marcado");
        assert!(volumes.iter().filter(|v| v.online).count() == 2);
    }

    #[test]
    fn gravar_de_novo_atualiza_sem_duplicar() {
        let mut db = db();
        let mut lista = gl_platform::listar_simulado();
        db.salvar_volumes(&lista).unwrap();

        lista[0].livre = 60_000_000_000;
        db.salvar_volumes(&lista).unwrap();

        let volumes = db.volumes().unwrap();
        assert_eq!(volumes.len(), 3);
        let c = volumes.iter().find(|v| v.letra == "C:").unwrap();
        assert_eq!(c.livre, 60_000_000_000);
    }

    #[test]
    fn busca_por_letra() {
        let mut db = db();
        db.salvar_volumes(&gl_platform::listar_simulado()).unwrap();

        let pendrive = db.volume_por_letra("E:").unwrap().unwrap();
        assert_eq!(pendrive.rotulo, "KINGSTON");
        assert_eq!(pendrive.kind, VolumeKind::Removivel);

        assert!(db.volume_por_letra("Z:").unwrap().is_none());
    }

    #[test]
    fn tipo_e_sistema_sobrevivem_ao_banco() {
        let mut db = db();
        db.salvar_volumes(&gl_platform::listar_simulado()).unwrap();

        let e = db.volume_por_letra("E:").unwrap().unwrap();
        assert_eq!(e.filesystem, FileSystem::Fat);
        assert_eq!(e.rotulo, "KINGSTON");
    }
}
