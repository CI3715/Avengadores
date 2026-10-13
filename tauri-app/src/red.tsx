
import { useState } from "react";
import axios from "axios";

interface RespuestaPing {
  estado: string;
  mensaje: string;
  version: string;
  timestamp: string;
}

export function Fetchinador(url: string) {
  const [data, setData] = useState<RespuestaPing | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [statusCode, setStatusCode] = useState(-1);
  const [latencia, setLatencia] = useState<number | null>(null);

  const verificar = () => {
    setLoading(true)
    setError(null)
    setData(null)
    setLatencia(null)

    // medir el tiempo de inicio para calcular la latencia
    const inicio = performance.now()

    axios
      .get(url)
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