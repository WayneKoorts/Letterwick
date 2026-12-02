<script lang="ts">
  const paths = {
    inbox: "m3 13 3-8h12l3 8v6H3z M3 13h5l2 3h4l2-3h5",
    archive: "M3 4h18v4H3z M5 8v12h14V8 M10 12h4",
    calendar: "M4 5h16v15H4z M8 3v5 M16 3v5 M4 10h16",
    settings: "M4 6h7m4 0h5 M4 12h2m4 0h10 M4 18h10m4 0h2 M11 3v6 M7 9v6 M15 15v6",
    search: "M16 16l5 5 M18 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0",
    letter: "M3 5h18v14H3z m0 0 9 8 9-8",
    back: "m10 5-7 7 7 7 M4 12h17",
  };
  export let name: keyof typeof paths;
</script>

<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={paths[name]} />
</svg>
