#!/usr/bin/env python3
"""Atualiza somente o bloco <script id="dados"> de dashboard/index.html.

Uso: python3 scripts/painel.py < alteracoes.json

Chaves aceitas no JSON de entrada:
  agora, como_testar, testes, trabalho, etapas, fila  -> substituem o valor inteiro
  fases       -> {"<numero>": {campos}}  atualiza a fase pelo número
  requisitos  -> {"RF-01": "feita"}       atualiza o estado do requisito
  decisoes    -> lista de decisões a acrescentar ou substituir pelo id
  registro    -> lista de textos; entram no topo com a data e hora atuais

O progresso (barra de 0 a 100%) é recalculado a cada execução: histórias de docs/plano.md
(cabeçalhos "#### HNN") contra os commits "HNN:" do git log. Sem alterações, rode com
`echo {} | python3 scripts/painel.py` só para recalcular.
"""
import json
import re
import subprocess
import sys
from datetime import datetime
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
PAINEL = RAIZ / "dashboard" / "index.html"
BLOCO = re.compile(r'(<script id="dados" type="application/json">)(.*?)(</script>)', re.S)
SUBSTITUIVEIS = {"agora", "como_testar", "testes", "trabalho", "etapas", "fila"}


def progresso():
    """Histórias do plano feitas (com commit "HNN:"), no total e sem as fases adiadas."""
    planejadas, adiadas, absorvidas, fase_adiada, fase_absorvida = [], set(), set(), False, False
    for linha in (RAIZ / "docs" / "plano.md").read_text(encoding="utf-8").splitlines():
        if linha.startswith("## "):
            fase_adiada = "(adiada" in linha or "(espera o usuário" in linha
            # Fase absorvida por outra: as histórias foram feitas com outros números.
            fase_absorvida = "(absorvida" in linha
        historia = re.match(r"#### (H\d+)\b", linha)
        if historia:
            planejadas.append(historia.group(1))
            if fase_absorvida:
                absorvidas.add(historia.group(1))
                continue
            # Fase adiada ou história marcada "(depende ...)": espera o usuário, não o agente.
            if fase_adiada or "(depende" in linha:
                adiadas.add(historia.group(1))

    assuntos = subprocess.run(["git", "log", "--format=%s"], cwd=RAIZ, capture_output=True, text=True, check=True).stdout
    feitas = set(absorvidas)
    for assunto in assuntos.splitlines():
        # "H06: ...", "H65 e H66: ...", "H104 a H111: ..."
        cabeca = re.match(r"((?:H\d+(?:, | e | a |\s)*)+):", assunto)
        if not cabeca:
            continue
        numeros = re.findall(r"H(\d+)", cabeca.group(1))
        if " a " in cabeca.group(1) and len(numeros) == 2:
            numeros = [str(n) for n in range(int(numeros[0]), int(numeros[1]) + 1)]
        feitas |= {f"H{int(n):02d}" for n in numeros}

    sem_adiadas = [h for h in planejadas if h not in adiadas]
    return {
        "feitas": sum(h in feitas for h in planejadas),
        "total": len(planejadas),
        "feitas_sem_adiadas": sum(h in feitas for h in sem_adiadas),
        "total_sem_adiadas": len(sem_adiadas),
    }


def aplicar(dados, alteracoes, agora):
    for chave in SUBSTITUIVEIS & alteracoes.keys():
        dados[chave] = alteracoes[chave]

    for numero, campos in alteracoes.get("fases", {}).items():
        fase = next(f for f in dados["fases"] if f["numero"] == int(numero))
        fase.update(campos)

    for rf, estado in alteracoes.get("requisitos", {}).items():
        requisito = next(r for r in dados["requisitos"] if r["id"] == rf)
        requisito["estado"] = estado

    for decisao in alteracoes.get("decisoes", []):
        existentes = [d for d in dados["decisoes"] if d["id"] == decisao["id"]]
        if existentes:
            existentes[0].update(decisao)
        else:
            dados["decisoes"].append(decisao)

    novos = [{"quando": agora.strftime("%d/%m %H:%M"), "o_que": texto} for texto in alteracoes.get("registro", [])]
    dados["registro"] = (novos + dados["registro"])[:30]
    dados["progresso"] = progresso()
    dados["atualizado_em"] = agora.strftime("%d/%m/%Y às %H:%M")
    return dados


def main():
    html = PAINEL.read_text(encoding="utf-8")
    encontrado = BLOCO.search(html)
    if not encontrado:
        sys.exit("bloco script#dados não encontrado")

    dados = aplicar(json.loads(encontrado.group(2)), json.load(sys.stdin), datetime.now())
    texto = "\n" + json.dumps(dados, ensure_ascii=False, indent=2) + "\n"
    PAINEL.write_text(html[: encontrado.start(2)] + texto + html[encontrado.end(2):], encoding="utf-8")


if __name__ == "__main__":
    main()
