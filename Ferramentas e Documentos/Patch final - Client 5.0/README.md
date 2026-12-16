# Patch Final — Client 5.0 (Aion Classic 5.0 — Lost Academy Group)

Esta documentação centraliza os links oficiais de download, conteúdo técnico e histórico permanente de versões do **Patch Final do Client 5.0** utilizado em conjunto com o emulador **GameForge (GSID 1)**.

---

## PATCH MAIS RECENTE

- **Versão / Marco:** `24/11/2026` — Patch Final Client 5.0 (Publicação Open Source Inicial)
- **Download do Patch:** [https://drive.google.com/file/d/1HG40mYkXW5872ObBTJ8sk5kyw1SqGJwr/view?usp=sharing](https://drive.google.com/file/d/1HG40mYkXW5872ObBTJ8sk5kyw1SqGJwr/view?usp=sharing)
- **Data da publicação:** `24/11/2026`
- **Conteúdo do patch:** Patch final do Client 5.0, incluindo portabilidade do Bard em 60%.

> [!IMPORTANT]
> ### Atualização Obrigatória da `version.dll` (`bin64`)
> Após baixar e aplicar o patch do Google Drive no cliente, é **necessário e obrigatório** recompilar a `version.dll` atualizada a partir da pasta `Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll` e copiar o binário compilado para dentro da pasta `bin64` do cliente — **somente se a `version.dll` atualmente em `Ferramentas e Documentos/Patch final - Client 5.0/bin64` estiver desatualizada em relação à última alteração efetuada no código-fonte dela**.
>
> - **Como validar:** compare a data/commit mais recente de `Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll` com o binário em `Ferramentas e Documentos/Patch final - Client 5.0/bin64/version.dll`.
> - **Se estiver desatualizada:** recompile a `version.dll` em `Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll` (`build.bat` ou `AionVersionDll.sln`) e copie a DLL gerada para `bin64` do cliente (mantendo também `Ferramentas e Documentos/Patch final - Client 5.0/bin64/version.dll` sincronizada).
> - **Se já estiver atualizada:** não é necessário recompilar; utilize diretamente a `version.dll` de `Ferramentas e Documentos/Patch final - Client 5.0/bin64` dentro da pasta `bin64` do cliente.

---

## Histórico de versões

| Data da Publicação | Identificação | Conteúdo do Patch | Link Oficial de Download | Status |
| :---: | :--- | :--- | :--- | :---: |
| **24/11/2026** | Patch Final Client 5.0 | Patch final do Client 5.0, incluindo portabilidade do Bard em 60% | [Google Drive](https://drive.google.com/file/d/1HG40mYkXW5872ObBTJ8sk5kyw1SqGJwr/view?usp=sharing) | **Atual** |

---

## BACKUPS E REFERÊNCIAS

- Espelho oficial de referência do patch de `24/11/2026`: [https://drive.google.com/file/d/1HG40mYkXW5872ObBTJ8sk5kyw1SqGJwr/view?usp=sharing](https://drive.google.com/file/d/1HG40mYkXW5872ObBTJ8sk5kyw1SqGJwr/view?usp=sharing)
- Proxy hook C++ (`version.dll`) incluída em código-fonte no repositório em [`Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll/`](../C%C3%B3digos%20bin64/C%C3%B3digo%20Fonte%20-%20Version.dll/README.md).
- Scripts de inicialização incluídos localmente nesta pasta:
  - `Start x64 - PORTUGUÊS BRASIL.bat` (idioma padrão Português)
  - `Start x64 - INGLÊS.bat` (opção em Inglês)

---

## Política Permanente de Versionamento

Sempre que uma nova versão do Patch do Client 5.0 for publicada no futuro:
1. A seção **PATCH MAIS RECENTE** deverá apontar sempre para o link mais atualizado;
2. O registro da versão anterior **deve ser movido/mantido cronologicamente** na tabela **Histórico de versões** com sua respectiva data, resumo do conteúdo e link preservado em **BACKUPS E REFERÊNCIAS**;
3. **Nunca sobrescrever ou apagar versões antigas** deste documento, garantindo rastreabilidade histórica completa para a comunidade e reproduções de testes.
