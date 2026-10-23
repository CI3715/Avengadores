// usePing.ts — Hook (antes "Fetchinador" en red.tsx) que maneja el estado del ping al servidor: data, loading, error, statusCode y latencia. La petición en sí vive en servicios/servidorServicio.ts.
import { useState } from "react";
import { hacerPing } from "../servicios/servidorServicio";
import type { RespuestaPing } from "../tipos/ping";

// Recibe la dirección del endpoint /ping y devuelve el estado de la conexión y la función verificar
export function usePing(url: string) {
  const [data, setData] = useState<RespuestaPing | null>(null); // respuesta del servidor si contestó bien
  const [loading, setLoading] = useState(false);                // true mientras se espera la respuesta
  const [error, setError] = useState<string | null>(null);      // mensaje para mostrar si algo falló
  const [statusCode, setStatusCode] = useState(-1);             // código HTTP recibido (-1 = aún no se verificó)
  const [latencia, setLatencia] = useState<number | null>(null); // tiempo de respuesta en milisegundos

  // Se ejecuta al presionar "Verificar Conexión con el Servidor"
  const verificar = () => {
    // Limpiar el resultado anterior antes de una nueva verificación
    setLoading(true)
    setError(null)
    setData(null)
    setLatencia(null)

    // medir el tiempo de inicio para calcular la latencia
    const inicio = performance.now()

    hacerPing(url)
      .then((response) => {
        setData(response.data);
        setStatusCode(response.status)
      })
      .catch((error) => {
        if(error.response){ // EL SERVIDOR RESPONDIO, pero con error... ñoelamadre
          setStatusCode(error.response.status)
          setError(`El servidor respondió con un error (código ${error.response.status})`);
        }
        else{ // y este adicional para cuando el server esta apagafo y no recive respuesta
          setStatusCode(0)
          setError(`No se recibió respuesta del servidor`);
        }
      } )
      .finally(() => {
        setLatencia(Math.round(performance.now() - inicio)) // calcular la latencia en milisegundos
        setLoading(false)
      })
  }
  return {data, loading, error, statusCode, latencia, verificar}
}
