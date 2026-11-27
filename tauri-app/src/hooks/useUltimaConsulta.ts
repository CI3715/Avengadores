import { useCallback, useRef } from "react";

// Una lectura anterior puede terminar después de la recarga que siguió a un cambio del libro.
export function useUltimaConsulta() {
  const ultima = useRef(0);
  return useCallback(() => {
    const consulta = ++ultima.current;
    return () => consulta === ultima.current;
  }, []);
}
