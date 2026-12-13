import { JurisprudenciaList } from "./JurisprudenciaList";

/** Consultas tributárias respondidas — "Pareceres" no RS, "Respostas de Consultas" em SP, COPAT em SC. */
export const ConsultasList = () => (
  <JurisprudenciaList
    colecao="consultas"
    titulo="Consultas Formais"
    singular="consulta formal"
    plural="consultas formais"
  />
);
