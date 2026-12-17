---
title: Grelha — Padrão profissional na era da IA (Relativist como cobaia)
date: 2026-12-17
status: decided
audience: [maintainer]
---

# Grelha de 17/12/2026 (00:44–00:53 BRT)

Contexto: o Filipe quer parar de programar com IA "como amador". Ele usa o Relativist como cobaia para
aprender as ferramentas que as empresas usam e, ao mesmo tempo, aparelhar o repo para seguir como
open-source. O plano completo fica em `2026-12-17-padrao-profissional-design.md`.

Premissas dele:
1. Não há receita mágica: cada projeto precisa de ferramentas diferentes. A intenção é extrair protocolos,
   regras gerais, boas práticas e o que é desejável num projeto na era da IA.
2. Não há progresso de harness sem benchs e evals: eles são obrigatórios.

Gatilho: o erro do Ágora (15/12). Um front inteiro foi feito sobre uma suposição nunca confirmada
(`produto.md:139`, "painel servido pelo núcleo"), quando a tela devia viver dentro do Chatwoot.

| ROUND | QUESTION | RECOMMENDED | ANSWER |
|---|---|---|---|
| R1 | Onde fica o upstream central (cards, tasks, planejamento) dos projetos pessoais | GitHub Projects (issues por repo + um Project do usuário que junta todos) | **GitHub Projects** |
| R2 | Quem paga as rodadas de eval do harness | Assinatura via `claude -p` | **Outra:** "vai depender do caso". Ele não usa só o Claude Code (há QH, Wobble e, no futuro, talvez um Hermes). Os benchs e evals precisam ser flexíveis, testados com vários modelos e harnesses. → o conjunto de tarefas é agnóstico; cada harness e cada modelo entra por um adaptador; o custo se decide por rodada |
| R3 | Revisor de PR por IA | CodeRabbit (público) + PR-Agent (privado, BYOK) | **CodeRabbit + PR-Agent** |
| R4 | Onde mora o padrão executável (workflows reutilizáveis, templates, configs) | Repo `andrade-filipe/.github` | **`andrade-filipe/.github`**. O protocolo escrito vai para o hub context-engineering |
| R5 | Medir a linha de base no Relativist durante a madrugada | Sim, local, só com ferramentas abertas | **Sim, medir local** |

## Decisões que tomei sozinho (ele corrige de manhã)
- O plano vai para a branch `docs/padrao-profissional`, com push e sem PR. `main` e `develop` não são tocadas.
- O repo `.github` fica só como rascunho local. Criar o repo no GitHub espera o OK dele.
- O merge continua com ele. A autonomia sobe por classe de mudança (a primeira candidata são as
  atualizações de dependência) e só com evidência dos evals.
- Documentação: o Markdown no repo é a fonte. Um grafo gerado serve aos agentes por MCP, e o Starlight
  renderiza os mesmos arquivos para gente.
- O plano tem uma seção que compara o EGIDE com o mercado (o risco 1 dele: construir o que já existe).
- Os subagentes estão liberados para a madrugada (00:53).
