// EstadoServidorPantalla.tsx — Pantalla de la Entrega 1 (Full Stack Ping): botón "Verificar Conexión con el Servidor", estado Conectado/Desconectado/Error, mensaje, versión, latencia y código HTTP. Usa el hook usePing.
// Por ahora su botón en la barra lateral está oculto (comentado en SideBar.tsx).
import { usePing } from "../../hooks/usePing";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import "./estadoServidor.css";

function EstadoServidorPantalla(){
    // Dirección local del servidor en modo desarrollo
    const {data, loading, error, statusCode, latencia, verificar} = usePing('http://127.0.0.1:3000/ping')
  return(
    <>
      <CabeceraPagina titulo="Estado del servidor" subtitulo="Solo para funciones compartidas; tus cuentas no pasan por aquí." />

      <div className="page-contenido">
        <section className="tarjeta estado-servidor">
          <button className="boton boton--primario" onClick={verificar} disabled={loading}>
            Verificar Conexión con el Servidor
          </button>

          {/* Estado según la última verificación */}
          <p>
            Estado:{" "}
            <strong>
              {loading ? "Verificando..." : data ? "Conectado" : error ? "Error" : "Desconectado"}
            </strong>
          </p>

          {/* Datos de la respuesta, solo si el servidor contestó bien */}
          {data && (
            <ul>
              <li>Mensaje: {data.mensaje}</li>
              <li>Versión: {data.version}</li>
              <li>Latencia: {latencia} ms</li>
              <li>Código HTTP: {statusCode}</li>
            </ul>
          )}
          {error && <p className="estado-servidor-error">{error}</p>}
        </section>
      </div>
    </>
  );
}

export default EstadoServidorPantalla
