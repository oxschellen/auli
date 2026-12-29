import { useEffectEvent, useLayoutEffect } from "react";

/**
 * O botão Voltar (do Android e do navegador). O app não tem rotas: sem isto, trocar de seção ou de
 * estado não entrava no histórico, e o primeiro Voltar saía do Auli.
 *
 * Cada entrada do histórico guarda a tela inteira naquele momento, um campo por parte dela: a aba
 * de estado, a seção e o manual abertos em cada estado e a camada aberta. Voltar relê a entrada, e
 * cada parte aplica o seu campo. A URL não muda (D-ABAS-1 ficou de fora).
 *
 * Uma entrada por mudança, criada no toque, e não uma entrada fixa recolocada a cada Voltar: o
 * Chrome pula no Voltar as entradas criadas sem toque do usuário, e o segundo seguido sairia.
 */
type Tela = Record<string, string | null | undefined>;

/** O campo da camada aberta: uma `Sobreposicao` ou a lista do tipo de consulta. */
const CAMADA = "camada";

const tela = (): Tela => history.state ?? {};

/** O valor de `campo` na entrada atual, que sobrevive ao recarregar a página. */
export const lerDaTela = (campo: string) => tela()[campo];

/** Avança para a tela atual com `mudanca`. Saindo de uma camada, ocupa o lugar dela: quem escolheu
 *  a seção no menu volta à seção anterior, não ao menu. */
function avancar(mudanca: Tela) {
  const nova = { ...tela(), [CAMADA]: undefined, ...mudanca };
  if (tela()[CAMADA]) history.replaceState(nova, "");
  else history.pushState(nova, "");
}

function useAoVoltar(tratar: () => void) {
  const aoVoltar = useEffectEvent(tratar);
  useLayoutEffect(() => {
    const ouvir = () => aoVoltar();
    window.addEventListener("popstate", ouvir);
    return () => window.removeEventListener("popstate", ouvir);
  }, []);
}

/** Põe `valor` no histórico a cada mudança e chama `restaurar` quando o Voltar (ou o Avançar) chega
 *  a uma tela em que ele era outro. */
export function useVoltar(
  campo: string,
  valor: string | null,
  restaurar: (valor: string | null) => void,
) {
  useLayoutEffect(() => {
    const atual = tela()[campo];
    if (atual === undefined) history.replaceState({ ...tela(), [campo]: valor }, "");
    else if (atual !== valor) avancar({ [campo]: valor });
  }, [campo, valor]);
  // Aba de estado fechada: sem isto, reabrir o estado cairia na seção em que ele foi fechado.
  // Recarregar a página não passa por aqui, e o campo fica.
  useLayoutEffect(() => () => history.replaceState({ ...tela(), [campo]: undefined }, ""), [campo]);

  useAoVoltar(() => {
    const anterior = tela()[campo];
    if (anterior !== undefined && anterior !== valor) restaurar(anterior);
  });
}

/** Passa reto pela entrada atual, cuja tela não existe mais (a aba do estado foi fechada). Antes
 *  corrige o campo: se não houver para onde voltar, a entrada fica igual ao que está na tela. */
export function passarReto(campo: string, valor: string | null) {
  history.replaceState({ ...tela(), [campo]: valor }, "");
  history.back();
}

/** O Voltar fecha a camada, em vez de trocar a tela embaixo dela. `aberta` é para quem fica montado
 *  também fechado (a lista do tipo de consulta); a `Sobreposicao` só existe aberta. */
export function useVoltarFecha(fechar: () => void, aberta = true) {
  useLayoutEffect(() => {
    if (!aberta) return;
    const minha = crypto.randomUUID();
    avancar({ [CAMADA]: minha });
    return () => {
      // Fechada pelo ×, pelo Esc ou pelo véu, a entrada dela sai do histórico. Depois do commit,
      // porque nele outra camada ou uma seção escolhida pode ocupar o lugar, e aí não há o que tirar.
      queueMicrotask(() => {
        if (tela()[CAMADA] === minha) history.back();
      });
    };
  }, [aberta]);
  useAoVoltar(fechar);
}
