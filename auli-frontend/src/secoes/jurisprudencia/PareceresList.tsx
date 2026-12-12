import { JurisprudenciaList } from "./JurisprudenciaList";

/** Consultas tributárias respondidas — "Pareceres" no RS, "Respostas de Consultas" em SP, COPAT em SC. */
export const PareceresList = () => (
  <JurisprudenciaList
    colecao="pareceres"
    titulo="Consultas Formais"
    singular="consulta formal"
    plural="consultas formais"
  />
);
