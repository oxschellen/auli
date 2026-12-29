/**
 * O logotipo do Auli, no desenho de `ícones/files/auli-icone-tinta-violeta/auli-wordmark-*.svg`.
 * Embutido, e não `<img>`, para as duas cores virem dos tokens: um arquivo só, certo nos dois modos.
 *
 * Uma unidade do desenho é 1px do cabeçalho, com as hastes em pixels inteiros: noutro tamanho elas
 * caem entre dois pixels e saem borradas. Por isso o tamanho é fixo.
 */
export const Marca = () => (
  <svg
    viewBox="0 0 60 25"
    width={60}
    height={25}
    role="img"
    aria-label="Auli"
    style={{ display: "block" }}
  >
    <g fill="var(--chakra-colors-fg-marca)">
      <path
        fillRule="evenodd"
        d="M0 24L9.6 0H14.4L24 24H19.6L17.28 18.2H6.72L4.4 24ZM8.2 14.5H15.8L12 5Z"
      />
      <circle cx="57" cy="3" r="3" />
    </g>
    <g fill="var(--chakra-colors-fg)">
      <path d="M26 8H30V16.4C30 19.2 31.2 20.7 33.4 20.7C35.7 20.7 37 19.1 37 16.4V8H41V24H37V22.3C36 23.6 34.5 24.3 32.6 24.3C28.5 24.3 26 21.6 26 17.2Z" />
      <path d="M46 0H50V24H46ZM55 8H59V24H55Z" />
    </g>
  </svg>
);
