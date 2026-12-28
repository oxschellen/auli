/**
 * O logotipo do Auli, no desenho de `ícones/files/auli-icone-tinta-violeta/auli-wordmark-*.svg`.
 * Embutido, e não `<img>`, para as duas cores virem dos tokens: um arquivo só, certo nos dois modos.
 */
export const Marca = ({ altura = 24 }: { altura?: number }) => (
  <svg
    viewBox="4.75 13 144 86"
    height={altura}
    role="img"
    aria-label="Auli"
    fill="none"
    strokeWidth={11}
    strokeLinecap="round"
    strokeLinejoin="round"
    style={{ display: "block" }}
  >
    <g stroke="var(--chakra-colors-fg-marca)">
      <polyline points="14,86 34,26 54,86" />
      <line x1="21" y1="67" x2="47" y2="67" />
    </g>
    <g stroke="var(--chakra-colors-fg)">
      <path d="M 66 54 V 70 A 16 16 0 0 0 98 70 V 54" />
      <line x1="98" y1="54" x2="98" y2="86" />
      <line x1="118" y1="26" x2="118" y2="86" />
      <line x1="138" y1="54" x2="138" y2="86" />
    </g>
    <circle cx="138" cy="33" r="7.5" fill="var(--chakra-colors-fg-marca)" />
  </svg>
);
