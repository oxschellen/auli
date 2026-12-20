import { apagarTexto, CHAVES, gravarTexto, useTextoGravado } from "../lib/storage";

/**
 * Quem está usando o Auli neste navegador (D-USR-*): o código que a pessoa escolheu, ou `null` para o
 * usuário padrão. Uma pessoa por navegador, em todas as abas de estado — a lista de notas é que é
 * de cada estado.
 */
export const useCodigo = () => useTextoGravado(CHAVES.codigo);

/** A forma canônica: maiúscula e minúscula valem o mesmo (o servidor faz igual). */
export const normalizarCodigo = (texto: string) => texto.trim().toLowerCase();

/** De 10 a 12 posições, só letras de A a Z e números. */
export const codigoValido = (texto: string) => /^[a-z0-9]{10,12}$/.test(normalizarCodigo(texto));

export const guardarCodigo = (codigo: string) =>
  gravarTexto(CHAVES.codigo, normalizarCodigo(codigo));

/** Sair: volta a ser o usuário padrão. As notas continuam no servidor. */
export const esquecerCodigo = () => apagarTexto(CHAVES.codigo);
