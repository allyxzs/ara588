#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): a bicicleta
desenhada com odômetro, a partir da saída real da demo."""
import json
import math
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
CEU, GRAMA, ASFALTO = (191, 227, 234), (143, 191, 127), (60, 64, 67)
QUADRO, QUADRO_ESC, PNEU, ARO = (29, 111, 95), (18, 70, 60), (34, 40, 42), (199, 206, 209)
TINTA, PAPEL, VERMELHO, AMARELO = (23, 63, 53), (247, 243, 232), (192, 57, 43), (244, 197, 66)
ODO_FUNDO, ODO_TEXTO = (20, 32, 28), (159, 232, 177)


def fonte(tamanho, negrito=False, mono=False):
    candidatos = (
        ("/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",)
        if mono else
        ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",)
        if negrito else
        ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",)
    )
    for caminho in candidatos + ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def roda(d, cx, cy, r, angulo):
    d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=PNEU, width=11)
    d.ellipse([cx - r + 13, cy - r + 13, cx + r - 13, cy + r - 13],
              outline=ARO, width=4)
    for k in range(6):
        a = angulo + k * math.pi / 3
        d.line([cx - (r - 14) * math.cos(a), cy - (r - 14) * math.sin(a),
                cx + (r - 14) * math.cos(a), cy + (r - 14) * math.sin(a)],
               fill=(154, 166, 171), width=3)
    d.ellipse([cx - 8, cy - 8, cx + 8, cy + 8], fill=(91, 107, 98))


def cena(resumo, progresso=1.0, alerta=False):
    """progresso gira as rodas, anda o asfalto e conta o odômetro."""
    im = Image.new("RGB", (W, H), CEU)
    d = ImageDraw.Draw(im)
    d.rectangle([0, 300, W, 352], fill=GRAMA)
    d.rectangle([0, 352, W, H], fill=ASFALTO)
    d.ellipse([692, 26, 756, 90], fill=AMARELO, outline=(224, 168, 30), width=4)
    for (x, y, w) in ((300, 42, 120), (540, 78, 92)):
        d.rounded_rectangle([x, y, x + w, y + 30], 15, fill=(255, 255, 255))
    # faixas do asfalto andando
    desloc = int(progresso * 216) % 108
    for x in range(-108, W + 108, 108):
        d.rectangle([x - desloc, 398, x - desloc + 54, 406], fill=AMARELO)
    d.text((W // 2, 30), "ARA 588 — Ciclismo", font=fonte(29, True),
           fill=TINTA, anchor="mm")
    # bicicleta: rodas, quadro, selim, guidão, pedivela
    angulo = progresso * math.pi * 3
    tras, frente, selim, guidao, centro = (205, 312), (625, 312), (330, 196), (578, 208), (428, 320)
    roda(d, *tras, 88, angulo)
    roda(d, *frente, 88, angulo)
    for a, b in ((tras, selim), (selim, guidao), (guidao, centro),
                 (centro, selim), (centro, tras)):
        d.line([a, b], fill=QUADRO, width=10)
    d.line([guidao, frente], fill=QUADRO_ESC, width=8)
    d.line([(414, 304), (212, 304)], fill=(60, 64, 67), width=4)
    d.ellipse([centro[0] - 24, centro[1] - 24, centro[0] + 24, centro[1] + 24],
              outline=(91, 107, 98), width=6)
    pa = angulo * 1.6
    for sinal in (1, -1):
        px = centro[0] + sinal * 34 * math.cos(pa)
        py = centro[1] + sinal * 34 * math.sin(pa)
        d.line([centro, (px, py)], fill=PNEU, width=7)
        d.rectangle([px - 15, py - 4, px + 15, py + 5], fill=PNEU)
    d.line([(330, 196), (318, 170)], fill=(91, 107, 98), width=7)
    d.rounded_rectangle([272, 158, 356, 174], 8, fill=(122, 74, 43))
    d.line([(578, 208), (596, 168)], fill=(91, 107, 98), width=7)
    d.arc([584, 146, 636, 196], start=270, end=110, fill=PNEU, width=8)
    d.text((452, 240), "ARA 588", font=fonte(20, True), fill=PAPEL, anchor="mm")
    # odômetro (ciclocomputador) contando até o km informado
    km = resumo["km_atual"] - 50 + 50 * progresso
    d.rounded_rectangle([26, 66, 252, 152], 12, fill=ODO_FUNDO,
                        outline=(11, 21, 18), width=4)
    d.text((44, 82), "ODÔMETRO", font=fonte(12, True), fill=(111, 174, 130),
           anchor="lm")
    d.text((44, 112), f"{km:.0f}", font=fonte(36, mono=True), fill=ODO_TEXTO,
           anchor="lm")
    d.text((196, 118), "km", font=fonte(16, True), fill=ODO_TEXTO, anchor="lm")
    d.text((44, 140),
           f"{str(resumo['velocidade_media_kmh']).replace('.', ',')} km/h média",
           font=fonte(14), fill=(201, 242, 212), anchor="lm")
    # placa com os números reais da demo
    d.rounded_rectangle([560, 252, 796, 344], 12, fill=PAPEL,
                        outline=QUADRO, width=4)
    d.rectangle([560, 252, 796, 282], fill=QUADRO)
    d.text((678, 267), "TREINOS", font=fonte(15, True), fill=PAPEL, anchor="mm")
    linhas = (
        f"{str(resumo['total_km']).replace('.', ',')} km em {resumo['total_treinos']} treinos",
        f"média {str(resumo['media_km']).replace('.', ',')} km · maior {str(resumo['maior_km']).replace('.', ',')} km",
        f"7 dias: {str(resumo['km_ultimos_7d']).replace('.', ',')} km",
    )
    for i, linha in enumerate(linhas):
        d.text((678, 296 + i * 19), linha, font=fonte(14, i == 0),
               fill=TINTA, anchor="mm")
    if alerta:
        vencida = next(m for m in resumo["manutencao"] if m["status"] == "vencida")
        d.rounded_rectangle([26, 252, 330, 300], 10, fill=(253, 236, 234),
                            outline=VERMELHO, width=4)
        d.text((178, 276), f"⚠ {vencida['item']} — vencida",
               font=fonte(16, True), fill=VERMELHO, anchor="mm")
    d.text((W // 2, 440),
           "treinos, rotas, manutenção e eventos · sem GPS fingido · 100% local",
           font=fonte(14, True), fill=PAPEL, anchor="mm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin/ara588"), "demo"],
                           capture_output=True, text=True, check=True)
    resumo = json.loads(saida.stdout)["resumo"]
    cena(resumo, 1.0, alerta=True).save(os.path.join(raiz, "assets/print.png"))
    quadros = ([cena(resumo, p / 7) for p in range(0, 8)]
               + [cena(resumo, 1.0)] * 2
               + [cena(resumo, 1.0, alerta=True)] * 3)
    quadros[0].save(os.path.join(raiz, "assets/demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=380, loop=0)
    print(f"print.png e demo.gif gerados ({len(quadros)} quadros)")


if __name__ == "__main__":
    main()
