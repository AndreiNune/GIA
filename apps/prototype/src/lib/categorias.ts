import { categories } from "../data/mock";
import { DEFAULT_CATEGORY_COLORS, type CategoryColor } from "./appearance";

/** Assuntos como o usuário os vê — nome e contagem, sem detalhes internos. */
export const CATEGORIAS = categories.map((c) => ({
  id: c.id,
  name: c.name,
  count: c.count,
  size: c.size,
  files: c.files,
}));

/** Aplica as cores escolhidas pelo usuário sobre a lista de assuntos. */
export function categoriasComCor(cores: Record<string, CategoryColor>) {
  return CATEGORIAS.map((c) => ({
    ...c,
    color: cores[c.id]?.color ?? DEFAULT_CATEGORY_COLORS[c.id]?.color ?? "#8ba4bc",
    icon: cores[c.id]?.icon ?? DEFAULT_CATEGORY_COLORS[c.id]?.icon ?? "folder",
  }));
}
