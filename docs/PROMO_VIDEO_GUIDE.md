# Promotional Showcase Video Guide (English Default → Portuguese BR Voiceover)

This guide explains how the **IcoCraft 2D** marketing showcase video (`icocraft-promo-en.mp4`) is produced and how to generate a **Portuguese (BR)** narrated version later in 3 quick steps.

---

## Requirements
- `ffmpeg` (on PATH)
- Python 3.10+ with `edge-tts`:
  ```bash
  pip install edge-tts
  ```

---

## Step-by-Step: Adding a Portuguese (BR) Voiceover Later

### Step 1 — Generate the Natural PT-BR Narration Audio
Use a warm, natural neural voice such as `pt-BR-AntonioNeural` (male) or `pt-BR-ThalitaMultilingualNeural` (female):

```powershell
python -m edge_tts `
  --voice "pt-BR-AntonioNeural" `
  --rate="-4%" `
  --text "Conheça o IcoCraft 2D. Um estúdio de ícones vetoriais cem por cento em Rust, gratuito e de código aberto. Alterne na mesma janela entre o modo manual e agentes de IA via MCP, sem precisar de chaves de API extras. De gravura clássica e Apple Liquid Glass até outline minimalista, duotone, flat geométrico e pixel art: trinta ícones do Global Fauna Pack criados direto no motor do IcoCraft. Baixe grátis no GitHub." `
  --write-media "exports/narration-pt-br.mp3"
```

### Step 2 — Swap the Audio Track onto the Master Video (Zero Re-Render Quality Loss)
Replace only the audio stream while keeping the exact 1080p video track untouched:

```powershell
ffmpeg -y `
  -i "exports/icocraft-promo-en.mp4" `
  -i "exports/narration-pt-br.mp3" `
  -c:v copy -c:a aac -b:a 192k `
  -map 0:v:0 -map 1:a:0 -shortest `
  "exports/icocraft-promo-pt-br.mp4"
```

### Step 3 — Verify & Publish
Play `exports/icocraft-promo-pt-br.mp4` to confirm timing and sync, then upload it to your GitHub Release or social channels (YouTube, LinkedIn, X, Reels).
