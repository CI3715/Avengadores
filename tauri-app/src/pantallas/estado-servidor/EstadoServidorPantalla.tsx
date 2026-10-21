// EstadoServidorPantalla.tsx — Pantalla de la Entrega 1 (Full Stack Ping): botón "Verificar Conexión con el Servidor", estado Conectado/Desconectado/Error, mensaje, versión, latencia y código HTTP. Usa el hook usePing.
import { usePing } from "../../hooks/usePing";

function EstadoServidorPantalla(){
    const {data, loading, error, statusCode, latencia, verificar} = usePing('http://127.0.0.1:3000/ping')
  return(
    <div>
      <h1> Cuentas Claras </h1>

      <button onClick={verificar} disabled={loading}>
        Verificar Conexión con el Servidor
      </button>

      <p>
        Estado:{" "}
        {loading ? "Verificando..." : data ? "Conectado" : error ? "Error" : "Desconectado"}
      </p>

      {data && (
        <ul>
          <li>Mensaje: {data.mensaje}</li>
          <li>Versión: {data.version}</li>
          <li>Latencia: {latencia} ms</li>
          <li>Código HTTP: {statusCode}</li>
        </ul>
      )}
      {error && <p>{error}</p>}
    </div>
  );
}

export default EstadoServidorPantalla
