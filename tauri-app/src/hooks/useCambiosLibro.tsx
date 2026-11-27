import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react";

type OrigenCambio = "personal" | "compartido";

interface CambiosLibro {
  versiones: Record<OrigenCambio, number>;
  avisarCambioLibro: (origen: OrigenCambio) => void;
}

const ContextoCambiosLibro = createContext<CambiosLibro | null>(null);

export function CambiosLibroProvider({ children }: { children: ReactNode }) {
  const [versiones, setVersiones] = useState({ personal: 0, compartido: 0 });
  const avisarCambioLibro = useCallback((origen: OrigenCambio) => {
    setVersiones((actuales) => ({ ...actuales, [origen]: actuales[origen] + 1 }));
  }, []);

  return (
    <ContextoCambiosLibro.Provider value={{ versiones, avisarCambioLibro }}>
      {children}
    </ContextoCambiosLibro.Provider>
  );
}

function useCambiosLibro() {
  const contexto = useContext(ContextoCambiosLibro);
  if (!contexto) throw new Error("Los cambios del libro requieren CambiosLibroProvider.");
  return contexto;
}

export function useAvisarCambioLibro() {
  return useCambiosLibro().avisarCambioLibro;
}

export function useVersionLibro(origen?: OrigenCambio) {
  const { versiones } = useCambiosLibro();
  return origen ? versiones[origen] : versiones.personal + versiones.compartido;
}

// Ejecuta la acción al cambiar la versión del libro. La carga inicial sigue a cargo de cada vista.
export function useAlCambiarLibro(accion: () => void, origen?: OrigenCambio) {
  const version = useVersionLibro(origen);
  const versionVista = useRef(version);
  useEffect(() => {
    if (version !== versionVista.current) {
      versionVista.current = version;
      accion();
    }
  }, [version, accion]);
}
