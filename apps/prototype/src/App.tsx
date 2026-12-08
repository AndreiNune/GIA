import { Shell } from "./components/Shell";
import { FilePreview } from "./components/FilePreview";
import { Toasts } from "./components/Toasts";
import { useStore } from "./lib/store";
import { Painel } from "./pages/Painel";
import { Volumes } from "./pages/Volumes";
import { Explorador } from "./pages/Explorador";
import { Categorias } from "./pages/Categorias";
import { Descartaveis } from "./pages/Descartaveis";
import { Planos } from "./pages/Planos";
import { Permissoes } from "./pages/Permissoes";
import { Configuracoes } from "./pages/Configuracoes";
import { DesignSistema } from "./pages/DesignSistema";

const PAGES = {
  painel: Painel,
  volumes: Volumes,
  explorador: Explorador,
  categorias: Categorias,
  descartaveis: Descartaveis,
  planos: Planos,
  permissoes: Permissoes,
  config: Configuracoes,
  design: DesignSistema,
};

export function App() {
  const { route } = useStore();
  const Page = PAGES[route];

  return (
    <>
      <Shell>
        <Page />
      </Shell>
      <FilePreview />
      <Toasts />
    </>
  );
}
