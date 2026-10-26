# Technical Specification: Connected Graphs & Flowcharts Engine (joaju-graph)

- **Ticket:** #1 (linked to joaju#61)
- **Branch:** `feat/1-graph-engine`
- **Standard:** GOST DD-TDD v1.1.0
- **Status:** Phase 3: Spec (Review & Discussion)

---

## 1. Overview & Scope

This specification defines **`joaju-graph`**, a pure Rust satellite crate for parsing and rendering connected graphs, flowcharts, UML structures, and cloud architectures.

It provides a single unified graph model replacing the legacy external dependencies on Kroki (Mermaid flowchart, PlantUML class/components, Graphviz DOT) and the external Go binary (`d2`).

Output formats:
1. Publication-grade Typst markup for embedding into Joaju academic documents.
2. Standalone, scalable SVG for previews, CLI, and web integrations.

---

## 2. Architecture & Pipeline

```mermaid
flowchart TD
    SRC["Source Text (flowchart / graph / D2 style)"] --> LEX["Lexer: nodes, shapes, arrows, labels"]
    LEX --> PARSE["AST Parser: GraphDiagram (Direction, Nodes, Edges)"]
    PARSE --> TOPO["Topological Sorter / Layer Assignment (BFS Rank)"]
    TOPO --> LAYOUT["Layered Coordinates Engine (TD / LR grid)"]
    LAYOUT --> REND_TYP["Typst Generator (#box, #image.decode)"]
    LAYOUT --> REND_SVG["SVG Generator (<svg>, <rect>, <polygon>, <line>, <text>)"]
```

---

## 3. Declarative Graph Syntax

### 3.1 Diagram Header & Direction
- `flowchart TD` (Top-to-Down, padrão)
- `flowchart LR` (Left-to-Right)
- `graph TD` / `graph LR`

### 3.2 Semantic Node Shapes
- `id[Rótulo Retangular]` — Processo / Caixa padrão
- `id{Condição de Decisão}` — Losango (Decisão lógica)
- `id[(Banco de Dados)]` — Cilindro (Armazenamento / Storage)
- `id((Terminal de Fluxo))` — Círculo (Início / Fim)
- `id` — Identificador simples sem forma explícita herda retângulo

### 3.3 Edges & Arrow Styles
- `A --> B` / `A -> B` — Conexão sólida direcionada
- `A -.-> B` — Conexão tracejada
- `A <--> B` — Conexão bidirecional
- Rotulagem de arestas:
  - `A -->|sim| B` (sintaxe Mermaid)
  - `A -> B: "porta 5432"` (sintaxe D2)

---

## 4. Layered Layout Algorithm

1. **Rank & Layer Assignment:**
   - Roots (nós com in-degree 0) recebem Rank 0.
   - Para cada aresta $u \to v$, $\text{rank}(v) = \max(\text{rank}(v), \text{rank}(u) + 1)$.
   - Agrupa nós por rank: $\text{Layers} = \{L_0, L_1, \dots, L_k\}$.
2. **Posicionamento Geométrico:**
   - **Modo TD (Top-Down):**
     - $Y(L) = \text{margin} + L \cdot (\text{node\_height} + \text{rank\_gap})$.
     - $X(L, i) = \text{margin} + i \cdot (\text{node\_width} + \text{node\_gap}) + \text{layer\_offset}$.
   - **Modo LR (Left-to-Right):**
     - $X(L) = \text{margin} + L \cdot (\text{node\_width} + \text{rank\_gap})$.
     - $Y(L, i) = \text{margin} + i \cdot (\text{node\_height} + \text{node\_gap}) + \text{layer\_offset}$.
3. **Traçado de Arestas:**
   - Linhas com marcadores de ponta de seta conectando o ponto médio inferior/direito do nó de origem ao ponto médio superior/esquerdo do nó de destino.
   - Rótulos de aresta posicionados no ponto médio com fundo suave para legibilidade.

---

## 5. Test Suite & Acceptance Criteria (GOST DD-TDD)

1. **Parser Tests (`tests/test_parser.rs`):**
   - Parse de formas de nós: retângulo `[...]`, losango `{...}`, cilindro `[(...)]`, círculo `((...))`.
   - Parse de arestas sólidas `-->`, tracejadas `-.->` e bidirecionais `<-->`.
   - Parse de rótulos de aresta `-->|rotulo|` e `: "rotulo"`.
   - Reconhecimento de direção `TD` e `LR`.
2. **Layout & SVG Tests (`tests/test_svg.rs`):**
   - Renderização completa de `<svg>`, `<rect>`, `<polygon>` (para losangos), `<text>`.
   - Validação de que nós filhos têm coordenadas $Y > Y_{\text{pai}}$ no modo TD.
3. **Typst Generator Tests (`tests/test_typst.rs`):**
   - Geração de markup Typst válido contendo `#box` ou `#image.decode`.
