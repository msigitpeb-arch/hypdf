<script lang="ts">
  import { parseRanges } from '../lib/ranges';

  interface Props {
    label: string;
    placeholder: string;
    value: string;
    pageCount: number;
    change?: (text: string) => void;
  }
  let { label, placeholder, value = $bindable(), pageCount, change }: Props = $props();

  const id = $props.id();
  const error = $derived(parseRanges(value, pageCount).error);
</script>

<label class="field">
  {label}
  <input
    bind:value={() => value, (text) => ((value = text), change?.(text))}
    {placeholder}
    spellcheck="false"
    aria-invalid={error !== null}
    aria-describedby={id}
  />
  <span {id} class={error ? 'error' : 'hint'}>
    {error ?? `Separate with commas, for example 1-5, 8. This file has ${pageCount} pages.`}
  </span>
</label>
