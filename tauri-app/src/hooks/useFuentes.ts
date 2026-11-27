// useFuentes.ts — Hook con la lista de fuentes para el desplegable "Fuente" de "Registrar tasa de cambio".
// Expone { fuentes, cargando, agregarFuente }. La lista es: las de fábrica (BCV, Estimación propia, Casa de cambio)
// + las que el usuario ya usó en tasas guardadas + las que agregó en esta ventana. Sin repetir ("BCV" y "bcv" son la misma).
//
// Mientras el núcleo no guarde las fuentes por separado, una fuente nueva queda guardada cuando se registra
// una tasa con ella (se recupera del historial de tasas). Cuando el núcleo tenga los comandos listar_fuentes y
// crear_fuente, se cambia solo este hook: cargar con listar_fuentes y guardar con crear_fuente en agregarFuente.
import { useCallback, useEffect, useState } from "react";
import { useVersionLibro } from "./useCambiosLibro";
import { listarTasas } from "../servicios/tasasServicio";
import { FUENTES_DE_FABRICA, claveFuente } from "../utilidades/fuentes";

// Agrega a la lista las fuentes nuevas, sin repetir; se queda con la forma en que se escribió primero
function unirSinRepetir(lista: string[], nuevas: string[]): string[] {
  const resultado = [...lista];
  for (const fuente of nuevas) {
    const limpia = fuente.trim();
    if (limpia !== "" && !resultado.some((f) => claveFuente(f) === claveFuente(limpia))) {
      resultado.push(limpia);
    }
  }
  return resultado;
}

export function useFuentes() {
  const [fuentes, setFuentes] = useState<string[]>(FUENTES_DE_FABRICA);
  const [cargando, setCargando] = useState(true);

  const versionLibro = useVersionLibro("personal");

  // Al abrir o incorporar eventos al libro, suma las fuentes de las tasas guardadas (incluidas las eliminadas, para no perder fuentes ya usadas)
  useEffect(() => {
    // Evita actualizar el estado si la ventana se cerró antes de que llegara la respuesta
    let activo = true;

    setCargando(true);
    listarTasas()
      .then((tasas) => {
        if (activo) setFuentes((actuales) => unirSinRepetir(actuales, tasas.map((t) => t.fuente)));
      })
      // Si falla, el desplegable sigue funcionando con las fuentes de fábrica
      .catch(() => {})
      .finally(() => {
        if (activo) setCargando(false);
      });

    return () => {
      activo = false;
    };
  }, [versionLibro]);

  // Agrega una fuente a la lista y devuelve cómo quedó escrita.
  // Si ya existía (ej. se escribe "bcv" y está "BCV"), no la repite y devuelve la que ya estaba.
  const agregarFuente = useCallback(
    (nombre: string): string => {
      const limpia = nombre.trim();
      const existente = fuentes.find((f) => claveFuente(f) === claveFuente(limpia));
      if (existente) return existente;
      setFuentes((actuales) => unirSinRepetir(actuales, [limpia]));
      return limpia;
    },
    [fuentes],
  );

  return { fuentes, cargando, agregarFuente };
}
