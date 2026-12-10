/**
 * Reduz a foto do celular (muitas vezes 4 MB ou mais) para um JPEG leve antes de enviar: o lado
 * maior fica com `lado` pixels, o bastante para o cardápio, e sobe rápido no 4G.
 */
export async function reduzir(arquivo: File, lado: number): Promise<File> {
    const imagem = await createImageBitmap(arquivo);
    const escala = Math.min(1, lado / Math.max(imagem.width, imagem.height));
    const tela = document.createElement('canvas');
    tela.width = Math.round(imagem.width * escala);
    tela.height = Math.round(imagem.height * escala);
    tela.getContext('2d')?.drawImage(imagem, 0, 0, tela.width, tela.height);
    const blob = await new Promise<Blob | null>((pronto) => tela.toBlob(pronto, 'image/jpeg', 0.82));
    return blob ? new File([blob], 'foto.jpg', { type: 'image/jpeg' }) : arquivo;
}
