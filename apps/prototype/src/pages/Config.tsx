import { useState } from "react";
import { Card, CardHead, Switch, Alert } from "../components/ui";
import { Icon } from "../components/Icons";
import { useStore } from "../lib/store";
import { MODULES, type ModuleId } from "../data/modules";

const SEÇÕES = [
  "Navegação",
  "Busca",
  "Prévia de arquivos",
  "Limpeza e organização",
  "Assistente",
  "Seus dados",
] as const;

export function Config() {
  const { toast, visibleModules, setModuleVisible, showAllModules, hideOptionalModules, go } = useStore();
  const [secao, setSecao] = useState<(typeof SEÇÕES)[number]>("Navegação");
  const [opts, setOpts] = useState({
    miniaturas: true,
    previaPdf: true,
    previaVideo: true,
    duranteBusca: false,
    guardarMiniaturas: true,
    confirmarGrandes: true,
    apagarDeVez: false,
    desfazer: true,
    assistenteLer: true,
    assistenteSugerir: true,
    assistentePermissao: false,
    avisos: true,
    atualizarSozinho: true,
  });
  const set = (k: keyof typeof opts) => (v: boolean) => setOpts((o) => ({ ...o, [k]: v }));

  const ocultos = MODULES.filter((m) => !visibleModules[m.id]).length;

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Configurações</p>
          <h1 className="page-title">Ajustes do DiskMind</h1>
          <p className="page-sub">
            Aqui fica o que não é aparência: quais partes aparecem no menu, como a busca se comporta e
            o que o assistente pode fazer. As regras de segurança não mudam.
          </p>
        </div>
      </div>

      <div className="settings-grid">
        <nav className="settings-nav" aria-label="Seções">
          {SEÇÕES.map((s) => (
            <button key={s} aria-current={secao === s} onClick={() => setSecao(s)}>
              {s}
            </button>
          ))}
        </nav>

        <div className="stack" style={{ gap: "var(--sp-4)" }}>
          {secao === "Navegação" && (
            <>
              <Card>
                <CardHead
                  title="O que aparece no menu"
                  sub="Mostre só as partes que você usa"
                  icon="layers"
                  actions={
                    <div className="row-gap">
                      <button className="btn btn--sm btn--ghost" onClick={showAllModules}>
                        Mostrar tudo
                      </button>
                      <button className="btn btn--sm btn--ghost" onClick={hideOptionalModules}>
                        Deixar só o essencial
                      </button>
                    </div>
                  }
                />
                <div className="card__body" style={{ paddingTop: 4 }}>
                  {MODULES.map((m) => (
                    <div className="setting-row" key={m.id} style={{ padding: "10px 0" }}>
                      <span
                        className="list__icon"
                        style={{ background: "var(--surface-3)", color: "var(--text-muted)", width: 30, height: 30 }}
                      >
                        <Icon name={m.icon} size={15} />
                      </span>
                      <div className="setting-row__text">
                        <b>{m.label}</b>
                        <small>{m.summary}</small>
                      </div>
                      <Switch
                        checked={visibleModules[m.id]}
                        onChange={(v) => {
                          setModuleVisible(m.id as ModuleId, v);
                          toast({
                            tone: v ? "ok" : "info",
                            title: v ? `${m.label} apareceu no menu` : `${m.label} saiu do menu`,
                            body: v ? "Você pode desligar depois quando quiser." : "Nada foi perdido; é só voltar aqui.",
                          });
                        }}
                        label={m.fixed ? "sempre visível" : undefined}
                      />
                    </div>
                  ))}
                  <div className="tiny faint" style={{ paddingTop: 10 }}>
                    {ocultos === 0
                      ? "Tudo visível agora."
                      : `${ocultos} parte(s) escondida(s). Guia e Configurações ficam sempre disponíveis.`}
                  </div>
                </div>
              </Card>
              <Alert tone="info" icon="sparkles">
                <b>Tornar as cores suas também é um ajuste.</b>
                <p>
                  Para mudar cores, cantos e tamanho do texto, abra{" "}
                  <button className="btn btn--sm btn--ghost" style={{ height: 20, padding: "0 4px" }} onClick={() => go("aparencia")}>
                    Aparência <Icon name="arrow-right" size={11} />
                  </button>
                </p>
              </Alert>
            </>
          )}

          {secao === "Busca" && (
            <Card>
              <CardHead title="Como a busca se comporta" icon="scan" />
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Pausar quando o computador estiver ocupado</b>
                  <small>Você não percebe a busca acontecendo</small>
                </div>
                <Switch checked onChange={() => {}} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Ir devagar em pendrives e HDs externos</b>
                  <small>Evita travar a cópia de arquivos</small>
                </div>
                <Switch checked onChange={() => {}} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Buscar só o que mudou desde a última vez</b>
                  <small>Deixa a atualização bem mais rápida</small>
                </div>
                <Switch checked onChange={() => {}} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Atualizar sozinho de vez em quando</b>
                  <small>Mantém os números sempre atuais</small>
                </div>
                <Switch checked={opts.atualizarSozinho} onChange={set("atualizarSozinho")} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Avisos de busca concluída</b>
                  <small>Um aviso discreto quando terminar</small>
                </div>
                <Switch checked={opts.avisos} onChange={set("avisos")} />
              </div>
            </Card>
          )}

          {secao === "Prévia de arquivos" && (
            <>
              <Card>
                <CardHead
                  title="Ver antes de decidir"
                  sub="Miniaturas e prévias dos seus arquivos"
                  icon="eye"
                />
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Mostrar miniaturas nas listas</b>
                    <small>Fotos, documentos e vídeos aparecem em miniatura</small>
                  </div>
                  <Switch checked={opts.miniaturas} onChange={set("miniaturas")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Prévia da primeira página de documentos</b>
                    <small>Abre o documento só para você ver, sem alterar nada</small>
                  </div>
                  <Switch checked={opts.previaPdf} onChange={set("previaPdf")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Miniatura de vídeos</b>
                    <small>Um quadro do vídeo, sem reproduzir o arquivo inteiro</small>
                  </div>
                  <Switch checked={opts.previaVideo} onChange={set("previaVideo")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Criar miniaturas durante a busca</b>
                    <small>Desligado é mais rápido: a prévia é criada quando você abre</small>
                  </div>
                  <Switch checked={opts.duranteBusca} onChange={set("duranteBusca")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Guardar as miniaturas</b>
                    <small>Assim elas abrem na hora da próxima vez</small>
                  </div>
                  <Switch checked={opts.guardarMiniaturas} onChange={set("guardarMiniaturas")} />
                </div>
              </Card>
              <Alert tone="warn" icon="shield">
                <b>A prévia é só para olhar.</b>
                <p>
                  Abrir a prévia não altera o arquivo e não envia nada para a internet. Ela existe para
                  você decidir com calma o que manter.
                </p>
              </Alert>
            </>
          )}

          {secao === "Limpeza e organização" && (
            <Card>
              <CardHead title="Suas proteções" sub="Você pode reforçar; não pode desligar o essencial" icon="shield-alert" />
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Pedir confirmação extra em limpezas grandes</b>
                  <small>Acima de 5 GB ou muitos arquivos</small>
                </div>
                <Switch checked={opts.confirmarGrandes} onChange={set("confirmarGrandes")} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Oferecer a opção de apagar de vez</b>
                  <small>Além da Lixeira. Sempre pede uma confirmação separada.</small>
                </div>
                <Switch checked={opts.apagarDeVez} onChange={set("apagarDeVez")} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Poder desfazer o que foi movido</b>
                  <small>Volta atrás enquanto os arquivos existirem</small>
                </div>
                <Switch checked={opts.desfazer} onChange={set("desfazer")} />
              </div>
            </Card>
          )}

          {secao === "Assistente" && (
            <>
              <Card>
                <CardHead title="O que o assistente pode fazer" sub="Ele sugere e explica; quem decide é você" icon="sparkles" />
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Consultar os seus arquivos</b>
                    <small>Só para olhar: o assistente não altera nada</small>
                  </div>
                  <Switch checked={opts.assistenteLer} onChange={set("assistenteLer")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Sugerir limpezas e organizações</b>
                    <small>As sugestões chegam como proposta e nunca se confirmam sozinhas</small>
                  </div>
                  <Switch checked={opts.assistenteSugerir} onChange={set("assistenteSugerir")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Dar permissão de administrador</b>
                    <small style={{ color: "var(--danger)" }}>Sempre bloqueado: só você pode permitir</small>
                  </div>
                  <Switch
                    checked={opts.assistentePermissao}
                    onChange={() =>
                      toast({
                        tone: "danger",
                        title: "Isso não é possível",
                        body: "Permissões só podem ser liberadas por você, nunca pelo assistente.",
                      })
                    }
                  />
                </div>
              </Card>
              <Alert tone="info" icon="info">
                <b>Como o assistente conversa com o DiskMind.</b>
                <p>
                  Por um canal separado, só para leitura e sugestões. Ele não tem acesso às suas
                  permissões nem à confirmação de limpezas.
                </p>
              </Alert>
            </>
          )}

          {secao === "Seus dados" && (
            <>
              <Card>
                <CardHead title="O que o DiskMind guarda" icon="database" />
                <div className="card__body">
                  <dl className="meta-list">
                    <div><dt>O que é guardado</dt><dd>a lista dos seus arquivos e os lugares</dd></div>
                    <div><dt>Onde fica</dt><dd>só neste computador, na pasta do DiskMind</dd></div>
                    <div><dt>Tamanho hoje</dt><dd>41,2 MB</dd></div>
                    <div><dt>Conteúdo dos arquivos</dt><dd>nunca é guardado nem enviado</dd></div>
                    <div><dt>Internet</dt><dd>o DiskMind não usa a internet</dd></div>
                  </dl>
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Ajudar a melhorar o DiskMind</b>
                    <small>Desligado. Nunca inclui nomes ou caminhos de arquivos.</small>
                  </div>
                  <Switch checked={false} onChange={() => {}} />
                </div>
              </Card>
              <div className="row-gap">
                <button
                  className="btn btn--quiet"
                  onClick={() => toast({ tone: "ok", title: "Miniaturas apagadas", body: "Elas são criadas de novo quando você abrir uma prévia." })}
                >
                  <Icon name="trash" size={14} /> Limpar miniaturas guardadas
                </button>
                <button
                  className="btn btn--ghost"
                  onClick={() => toast({ tone: "info", title: "Lista exportada", body: "Um arquivo com nomes e tamanhos, sem o conteúdo dos arquivos." })}
                >
                  <Icon name="download" size={14} /> Exportar a lista
                </button>
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
