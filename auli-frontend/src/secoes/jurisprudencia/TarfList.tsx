import { JurisprudenciaList } from "./JurisprudenciaList";
import { useSelectedEntity } from "../../contexto/EntityContext";

/**
 * Acórdãos do tribunal administrativo da entidade — o segundo grau do contencioso tributário
 * estadual: o TARF no RS, o TAT em SC (D-TAT-4, `docs/ESTUDO-SC-TAT.md`).
 *
 * Mesmo formato dos pareceres, com outro papel: o `numero` é o do acórdão, o `assunto` é a ementa (no
 * TAT, o cabeçalho dela em caixa alta) e o `resumo` vem do próprio acórdão — a fundamentação do
 * cabeçalho no TARF, a ementa inteira no TAT —, não uma sinopse gerada.
 */
export const TarfList = () => {
  const { tribunal } = useSelectedEntity();
  return (
    <JurisprudenciaList
      colecao="tarf"
      titulo={`Acórdãos ${tribunal.sigla}`}
      singular="acórdão"
      plural="acórdãos"
    />
  );
};
