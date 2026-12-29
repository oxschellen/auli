/**
 * O logotipo do Auli, no desenho de `ícones/files/auli-icone-tinta-violeta/auli-wordmark-*.svg`.
 * Embutido, e não `<img>`, para as duas cores virem dos tokens: um arquivo só, certo nos dois modos.
 *
 * Uma unidade do desenho é 1px do cabeçalho, com as hastes em pixels inteiros: noutro tamanho elas
 * caem entre dois pixels e saem borradas. Por isso o tamanho é fixo.
 */
export const Marca = () => (
  <svg
    viewBox="0 0 55 23"
    width={55}
    height={23}
    role="img"
    aria-label="Auli"
    style={{ display: "block" }}
  >
    <g fill="var(--chakra-colors-fg-marca)">
      <path
        fillRule="evenodd"
        d="M0 22L8.8 0H13.2L22 22H17.8L15.6 16.5H6.4L4.2 22ZM7.8 13H14.2L11 5Z"
      />
      <circle cx="52" cy="2.75" r="2.75" />
    </g>
    <g fill="var(--chakra-colors-fg)">
      <path d="M24 7H28V15.1C28 17.6 29 18.9 31 18.9C33 18.9 34 17.5 34 15.1V7H38V22H34V20.5C33.1 21.7 31.7 22.3 30 22.3C26.3 22.3 24 19.9 24 15.9Z" />
      <path d="M42 0H46V22H42ZM50 7H54V22H50Z" />
    </g>
  </svg>
);
