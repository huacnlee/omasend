<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512">
  <title>Omasend</title>
  <desc>Omasend's pixel mark in the theme's colors: stepped corner brackets, segmented edges and a solid central packet in the main color, on a dark tile, with a hard shadow.</desc>
  <defs>
    <linearGradient id="main" x1="0" y1="0" x2="1" y2="1">
      <stop stop-color="{{ icon_main }}"/>
      <stop offset="1" stop-color="{{ icon_main_end }}"/>
    </linearGradient>
    <!-- The mark's own geometry, from assets/logo.svg (a 32-unit grid). -->
    <path id="mark" d="M4 2h6v4H6v4H2V6h2zM22 2h6v4h2v4h-4V6h-4zM2 22h4v4h4v4H4v-4H2zM26 22h4v4h-2v4h-6v-4h4zM12 4h8v2h-8zM26 12h2v8h-2zM12 26h8v2h-8zM4 12h2v8H4zM10 10h12v12H10z"/>
  </defs>
  <g transform="translate(256 256) scale(1.2) translate(-256 -256)">
    <!-- The tile; one hard shadow, as Hype's slides. -->
    <rect x="84" y="84" width="344" height="344" rx="26" fill="{{ icon_shadow }}" transform="translate(0 8)"/>
    <rect x="84" y="84" width="344" height="344" rx="26" fill="{{ icon_body }}" stroke="{{ icon_edge }}" stroke-width="3"/>
    <!-- The mark at 8.5px a unit, centered, in one color as in the original. -->
    <g transform="translate(120 120) scale(8.5)">
      <use href="#mark" fill="{{ icon_shadow }}" transform="translate(0 0.9412)"/>
      <use href="#mark" fill="url(#main)"/>
    </g>
  </g>
</svg>
