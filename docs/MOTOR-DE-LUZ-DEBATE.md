# Debate: motor de luz para substituir o ray tracing (18/12)

Dois subagentes (Sonnet), cada um defendendo uma abordagem. Rodada 1: propostas. Rodada 2: réplicas.
Nada foi implementado: são propostas, com suposições marcadas.

---

## Rodada 1 — A: traçado em espaço de tela DENTRO dos shaders de luz do jogo

**Verificado no código:**
- `crates/bogdy-shader/src/emit/sites.rs` e `emit/rayquery.rs:129-180` traduzem o percurso de BVH do console para `AllocateRayQuery`/`TraceRayInline`/`Proceed`. Os sites com candidato viram um loop `Proceed` por lane.
- `BOGDY_RT=off` (`rt.rs:271-283`): nada é construído; todo raio testa uma TLAS "vazia" (um triângulo a 17 000 km, `rt.rs:631-643`). Todo raio dá miss, e por isso a luz vaza.
- Os shaders de substituição ficam em `Kowalski\shaders\replace-amd\` (158 arquivos). Já existe um mecanismo de **variantes por pasta** (`shader_replace.rs:526-539`, `wanted_variants`/`swap_in_variant`, hoje usado por `BOGDY_RT_CAND_CAP` e `BOGDY_SHADOW_TILE_MERGE`). Uma pasta `ss-light/` ligada por `BOGDY_LIGHT=screen` cabe ali sem infraestrutura nova.
- Programas com HLSL editável: `0f9382de73901605` (ScreenProbes_TraceRays_BVH_Shared_ShaderBinning, 3447 linhas), `a74a0746279f960d` (IrradianceCache_GatherVBuffer, 3879), `3adb6fc86da11a5b` e `aeb93e0888250bd3`. `117143a278e9a631` (BentCones) não tem HLSL.
- **Ponto crítico:** depois do walk, os programas leem do hit a instância, o triângulo, `t`, a face, as barycêntricas, `InstanceIndex` e os índices de geometria/primitiva. Um hit em espaço de tela não tem esses IDs.

**Proposta:** `BOGDY_LIGHT=rt|screen|off` (padrão `rt`); `screen` implica `BOGDY_RT=off`.
- Em cada substituição, o bloco `RayQuery…Proceed` vira `ss_trace()`, um ray-march em hi-Z com refinamento e teste de espessura.
- O que sai da tela vira "miss de céu", amostrado do irradiance cache / céu do jogo. Os bent cones dão a visibilidade.
- **VRAM:** libera ~0,8–1,5 GB; adiciona ~11 MB de hi-Z.
- **Protótipo mínimo:** só o `0f9382de73901605`, só o site 1. Métricas: VRAM, FPS, captura A/B contra `rt` e `off`.

**Fraquezas admitidas:**
- O pós-hit precisa ser reescrito por programa (3000+ linhas, ~20 hashes).
- Ainda não sabe achar o depth buffer.
- Não vê nada fora da tela.
- Um ray-march sem teto de passos pode causar hang.
- Sombras e reflexos por RT continuam errados.

**Ataque ao rival:**
- O motor de mundo teria que reescrever buffers de formato não documentado do jogo.
- Ele só produz algo útil quando está completo.
- **Concessão:** o rival ganha em qualidade fora da tela. Saída proposta: um híbrido.

---

## Rodada 1 — B: motor de luz próprio em espaço de mundo (voxel/SDF), sem BVH

**Verificado no código:**
- A camada intercepta toda construção de estrutura (`bvh.rs:115-156`: prebuild, build, rehydrate, copy). O build lê vértices, índices, transformadas por geometria e as instâncias da TLAS (`rt.rs:15-27`), então **a camada já vê a geometria de mundo completa**.
- O pool de posições (`rt.rs:74-79`, 512 MB, reservado e mapeado sob demanda) recebe uma cópia de 36 bytes por triângulo, via o passe `TRIANGLES` (`rt.rs:5396`). Os shaders de substituição já leem esse pool (`u254`, `u248+k`; o `.views` de `0fa0a1fcb90a8d21` declara `positions`).
- `BOGDY_RT=off` usa `OFF_SIZE` no prebuild e não constrói nada (`rt.rs:290`).
- Os 21 programas GUARDED (`indirect.rs:783-805`) formam três famílias: ScreenProbes_TraceRays (9), VBuffer (11) e BentCones.

**Proposta:** `BOGDY_LIGHT=rt|voxel|hybrid` (padrão `rt`).
- No modo `voxel`, nenhuma BVH é construída. Os builds alimentam um passe nosso de voxelização num clipmap de 3–4 cascatas de 128³ (SDF grosseiro, ~30–60 MB).
- Os 9 `ScreenProbes_TraceRays_*` são substituídos por hash: `RayQuery` vira sphere tracing no campo.
- `hybrid`: RT de hardware só com oclusores grandes (máscara 0 para os pequenos) + voxel para o resto.
- **VRAM (estimativa):** −0,7 a −1,3 GB; `hybrid` ~300–500 MB.

**Plano:**
1. Medir primeiro com `BOGDY_RT_POSITIONS_MB=128`.
2. Voxelizar sem consumir; medir o custo.
3. Substituir um hash (`0f9382de73901605`).
4. Os outros ScreenProbes.
5. Decidir os VBuffer.

**Fraquezas admitidas:**
- Os `VBuffer_*` provavelmente precisam de primitivo/barycêntrica: o campo de distância não os atende, então o ganho pode ser parcial.
- Geometria dinâmica é cara.
- Vaza em paredes finas.
- Esforço grande.

**Ataque ao rival:**
- Espaço de tela não vê fora da tela nem atrás da câmera, justamente o que os probes (raios em todas as direções) precisam.
- Fica instável quando a câmera gira.
- Não corrige o vazamento de interiores, só o disfarça.

---

## Rodada 2 — réplica de A

- **Cedeu:** para os probes (raios em toda a esfera), espaço de tela puro não deve ser o motor principal. O fallback dá visibilidade falsa.
- **Corrigiu B (verificado):**
  - Com `BOGDY_RT=off` **nenhuma geometria é coletada**: `pool_bytes()` = 1 MiB (`rt.rs:184-186`); `built`/`rehydrated`/`copied` retornam antes de copiar (`rt.rs:2662-2666, 2843, 2883`). Um modo voxel precisaria de um terceiro estado: "sem BVH, mas copiando posições".
  - Os 30–60 MB de B ignoram a radiância por voxel.
  - O `hybrid` com máscara 0 não está verificado: as máscaras vêm do jogo.
  - Revoxelização incremental não existe.
- **Proposta final:**
  - Passo 0 sem shader: medir VRAM e FPS desligando uma família GUARDED por vez.
  - Depois, um híbrido no `0f9382de73901605` site 1: hi-Z na tela + uma cascata 64³ fora dela.
  - Sucesso: VRAM −600 MB, FPS acima do `rt`, interior sem vazamento.
  - Abandono: o campo custar >200 MB ou >2 ms, ou exigir reescrever mais da metade do shader.

## Rodada 2 — réplica de B

- **Cedeu:** o SDF puro não basta. O pós-hit do `0f9382de73901605` (linhas 1110-1121, 1293-1356) grava instância, geometria, primitiva, barycêntricas e t num payload: o hit é um registro completo.
- **Criticou A:**
  - Sem localizar o depth, o protótipo não roda.
  - "Miss de céu" só troca vazamento global por vazamento de borda.
  - Ray-march sem teto pode causar hang.
- Voxel com ID por voxel resolve instância e geometria, mas não primitiva nem barycêntrica. Antes de investir, é preciso rastrear o que `_12096`/`_12104` alimentam.
- **Proposta final:** híbrido com TLAS reduzida (só instâncias grandes) + campo grosseiro só no miss.
  - Primeiro medir `BOGDY_RT_POSITIONS_MB` menor e o filtro de TLAS.
  - Sucesso: VRAM −500 MB, FPS de ~10 para ≥20, sem vazamento em interior.

## Síntese (Claude, coordenador)

Os dois convergiram:
1. **Medir antes de escrever qualquer shader.** Ninguém sabe ainda quanto do estouro é do RT nem qual família de programas domina o custo.
2. **A substituição completa é cara:** os programas de luz consomem o hit como registro de geometria (instância, primitiva, barycêntrica). Nenhum método barato fabrica isso fora da tela.
3. **Os 11 programas `VBuffer_*` não têm solução** em nenhuma das duas propostas.
4. Se valer a pena, o caminho é um híbrido aplicado a um programa só, com critérios de sucesso e abandono definidos antes.

Os passos 0 coincidem com a medição de VRAM por nome (`BOGDY_MEM_LOG=1`). Nada foi implementado.
