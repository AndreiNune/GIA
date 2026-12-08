import { Shell } from "./components/Shell";
import { FilePreview } from "./components/FilePreview";
import { Toasts } from "./components/Toasts";
import { useStore } from "./lib/store";
import { Visao } from "./pages/Visao";
import { Espacos } from "./pages/Espacos";
import { Arquivos } from "./pages/Arquivos";
import { Assuntos } from "./pages/Assuntos";
import { Limpeza } from "./pages/Limpeza";
import { Organizar } from "./pages/Organizar";
import { Permissao } from "./pages/Permissao";
import { Aparencia } from "./pages/Aparencia";
import { Ajuda } from "./pages/Ajuda";
import { Config } from "./pages/Config";

const PAGINAS = {
  visao: Visao,
  espacos: Espacos,
  arquivos: Arquivos,
  assuntos: Assuntos,
  limpeza: Limpeza,
  organizar: Organizar,
  permissao: Permissao,
  aparencia: Aparencia,
  ajuda: Ajuda,
  config: Config,
};

export function App() {
  const { route } = useStore();
  const Pagina = PAGINAS[route] ?? Visao;

  return (
    <>
      <Shell>
        <Pagina />
      </Shell>
      <FilePreview />
      <Toasts />
    </>
  );
}
