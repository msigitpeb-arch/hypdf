<script module lang="ts">
  const files = import.meta.glob<string>(
    '/node_modules/@phosphor-icons/core/assets/regular/{align-top,arrows-down-up,arrow-counter-clockwise,arrow-clockwise,arrow-left,arrow-right,arrow-up-right,browsers,caret-left,caret-right,check,clock-counter-clockwise,copy,crop,cursor-text,dots-six-vertical,download-simple,file-dashed,file-jpg,file-zip,files,floppy-disk,flow-arrow,folder-open,hash,highlighter,image,lightning,lock-simple,lock-simple-open,magnifying-glass,moon,pencil-simple,plus,rectangle,scan,scissors,shield-check,signature,scribble,squares-four,stack,stamp,sun,text-align-center,text-align-left,text-align-right,text-strikethrough,text-underline,textbox,trash,upload-simple,warning,x}.svg',
    { query: '?raw', import: 'default', eager: true },
  );
  const icons = new Map(
    Object.entries(files).map(([path, svg]) => [path.split('/').at(-1)?.replace('.svg', ''), svg]),
  );
</script>

<script lang="ts">
  let { name, size = 20 }: { name: string; size?: number } = $props();
</script>

<!-- The markup comes from the bundled icon package only. -->
<span class="icon" style:--size="{size}px" aria-hidden="true">{@html icons.get(name) ?? ''}</span>

<style>
  .icon {
    display: flex;
    flex: none;
  }

  .icon :global(svg) {
    width: var(--size);
    height: var(--size);
  }
</style>
