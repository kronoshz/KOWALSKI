import { useCallback, useEffect, useState } from "react";
import { api, errorText } from "../../api";
import { Row } from "../../components/Controls";
import { useStore } from "../../app/store";

const CHANGED = "kowalski:background-changed";

/** O tipo da imagem pelos primeiros bytes; o backend já recusa o que não é imagem. */
function mimeOf(bytes: Uint8Array): string | null {
  if (bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4e && bytes[3] === 0x47) return "image/png";
  if (bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) return "image/jpeg";
  if (bytes.length > 12 && bytes[8] === 0x57 && bytes[9] === 0x45 && bytes[10] === 0x42 && bytes[11] === 0x50) return "image/webp";
  return null;
}

function useBackgroundUrl(): string | null {
  const [url, setUrl] = useState<string | null>(null);
  const load = useCallback(async () => {
    try {
      const bytes = new Uint8Array(await api.backgroundGet());
      const mime = bytes.length > 0 ? mimeOf(bytes) : null;
      setUrl((old) => {
        if (old) URL.revokeObjectURL(old);
        return mime ? URL.createObjectURL(new Blob([bytes], { type: mime })) : null;
      });
    } catch {
      setUrl(null);
    }
  }, []);
  useEffect(() => {
    void load();
    window.addEventListener(CHANGED, load);
    return () => window.removeEventListener(CHANGED, load);
  }, [load]);
  return url;
}

/** O fundo atrás de tudo: a imagem da pessoa desfocada, ou o pôr do sol em CSS. */
export function Background() {
  const url = useBackgroundUrl();
  return (
    <div className={`app-bg${url ? " app-bg--image" : ""}`} aria-hidden="true">
      {url && <div className="app-bg__image" style={{ backgroundImage: `url(${url})` }} />}
    </div>
  );
}

/** A linha das Configurações para escolher ou tirar a imagem de fundo. */
export function BackgroundRow() {
  const { t, notify } = useStore();
  const [has, setHas] = useState(false);
  const url = useBackgroundUrl();
  useEffect(() => setHas(url !== null), [url]);
  const choose = async () => {
    try {
      if (await api.backgroundChoose()) window.dispatchEvent(new Event(CHANGED));
    } catch (e) {
      notify("fault", errorText(e));
    }
  };
  const clear = async () => {
    try {
      await api.backgroundClear();
      window.dispatchEvent(new Event(CHANGED));
    } catch (e) {
      notify("fault", errorText(e));
    }
  };
  return (
    <Row
      label={t("Imagem de fundo", "Background image")}
      about={t(
        "Uma imagem sua (PNG, JPG ou WebP), mostrada desfocada atrás do launcher. Sem imagem, o fundo é um pôr do sol. A cópia fica só neste PC.",
        "An image of yours (PNG, JPG or WebP), shown blurred behind the launcher. With none, the background is a sunset. The copy stays on this PC.",
      )}
    >
      <div className="pair">
        <button type="button" className="button button--quiet" onClick={() => void choose()}>
          {t("Escolher imagem", "Choose image")}
        </button>
        {has && (
          <button type="button" className="button button--quiet" onClick={() => void clear()}>
            {t("Remover", "Remove")}
          </button>
        )}
      </div>
    </Row>
  );
}
