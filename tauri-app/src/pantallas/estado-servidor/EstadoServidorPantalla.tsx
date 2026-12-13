import { useCallback, useEffect, useState, type FormEvent } from "react";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import { usePing } from "../../hooks/usePing";
import { useSesion } from "../../hooks/useSesion";
import { useUltimaConsulta } from "../../hooks/useUltimaConsulta";
import { configurarUrlServidor, obtenerUrlServidor } from "../../servicios/servidorServicio";
import type { ErrorApp } from "../../tipos/errores";
import "./estadoServidor.css";

function validarDireccion(direccion: string): string | null {
  try {
    const url = new URL(direccion);
    if (!url.hostname || (url.protocol !== "https:" && url.protocol !== "http:")) {
      return "Escribe una dirección completa que empiece por https:// o http://.";
    }
    if (url.username || url.password) return "Escribe la dirección sin usuario ni contraseña.";
    if (/[?#]/.test(direccion)) return "Escribe la dirección base sin parámetros ni fragmentos.";
    return null;
  } catch {
    return "Escribe una dirección completa que empiece por https:// o http://.";
  }
}

function EstadoServidorPantalla() {
  const { estado: estadoSesion } = useSesion();
  const { data, loading, error, statusCode, latencia, verificar } = usePing();
  const iniciarConsulta = useUltimaConsulta();
  const [direccionGuardada, setDireccionGuardada] = useState<string | null>(null);
  const [edicion, setEdicion] = useState<string | null>(null);
  const [errorDireccion, setErrorDireccion] = useState<ErrorApp | null>(null);
  const [operacion, setOperacion] = useState<"cargar" | "guardar" | null>("cargar");
  const [guardada, setGuardada] = useState(false);

  const direccion = edicion ?? direccionGuardada ?? "";
  const cambioPendiente = direccionGuardada !== null && direccion.trim() !== direccionGuardada;
  const puedeEditar = direccionGuardada !== null && estadoSesion === "sin-sesion" && !operacion && !loading;
  const estado = loading ? "Verificando…" : data ? "Conectado" : error ? "Error en la verificación" : "Sin verificar";
  const errorCampo = errorDireccion?.campo === "url_servidor" ? errorDireccion.mensaje : null;
  const puedeGuardar = puedeEditar && (cambioPendiente || (errorDireccion !== null && !errorCampo));

  const cargarDireccion = useCallback(async () => {
    const esUltima = iniciarConsulta();
    setOperacion("cargar");
    setErrorDireccion(null);
    try {
      const actual = await obtenerUrlServidor();
      if (esUltima()) setDireccionGuardada(actual);
    } catch (e) {
      if (esUltima()) setErrorDireccion(e as ErrorApp);
    } finally {
      if (esUltima()) setOperacion(null);
    }
  }, [iniciarConsulta]);

  useEffect(() => {
    cargarDireccion();
  }, [cargarDireccion]);

  async function guardarDireccion(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (!puedeGuardar) return;
    const entrada = direccion.trim();
    const mensaje = validarDireccion(entrada);
    if (mensaje) {
      setErrorDireccion({ campo: "url_servidor", mensaje });
      return;
    }

    const esUltima = iniciarConsulta();
    setOperacion("guardar");
    setErrorDireccion(null);
    setGuardada(false);
    try {
      const actual = await configurarUrlServidor(entrada);
      if (!esUltima()) return;
      setDireccionGuardada(actual);
      setEdicion(null);
      setGuardada(true);
      await verificar();
    } catch (e) {
      if (!esUltima()) return;
      const error = e as ErrorApp;
      setErrorDireccion(error);
      if (error.campo !== "url_servidor") {
        const actual = await obtenerUrlServidor().catch(() => null);
        if (esUltima() && actual !== null && actual !== direccionGuardada) {
          setDireccionGuardada(actual);
          await verificar();
        }
      }
    } finally {
      if (esUltima()) setOperacion(null);
    }
  }

  return (
    <>
      <CabeceraPagina titulo="Estado del servidor" subtitulo="Consulta la conexión del espacio compartido." />

      <div className="page-contenido">
        <section className="tarjeta estado-servidor" aria-labelledby="servidor-direccion-titulo">
          <h2 id="servidor-direccion-titulo" className="tarjeta-encabezado-titulo">Dirección del servidor</h2>
          <form className="estado-servidor-formulario" onSubmit={guardarDireccion} noValidate>
            <CampoFormulario etiqueta="URL" htmlFor="servidor-direccion" error={errorCampo}>
              <input
                id="servidor-direccion"
                type="url"
                value={direccion}
                disabled={!puedeEditar}
                aria-invalid={Boolean(errorCampo)}
                autoComplete="off"
                spellCheck={false}
                onChange={(evento) => {
                  setEdicion(evento.target.value);
                  setErrorDireccion(null);
                  setGuardada(false);
                }}
              />
            </CampoFormulario>
            {operacion === "cargar" && <p className="texto-explicativo" role="status">Cargando la dirección…</p>}
            {estadoSesion !== "sin-sesion" && estadoSesion !== "comprobando" && (
              <p className="texto-explicativo">Cierra sesión desde el menú de usuario para cambiar de servidor.</p>
            )}
            {errorDireccion && !errorCampo && (
              <MensajeError
                mensaje={errorDireccion.mensaje}
                onReintentar={direccionGuardada === null ? cargarDireccion : undefined}
              />
            )}
            <button type="submit" className="boton boton--primario" disabled={!puedeGuardar}>
              {operacion === "guardar" ? "Guardando…" : "Guardar y verificar"}
            </button>
            {guardada && <p className="aviso-exito" role="status">Dirección guardada.</p>}
          </form>
        </section>

        <section className="tarjeta estado-servidor" aria-labelledby="servidor-conexion-titulo">
          <h2 id="servidor-conexion-titulo" className="tarjeta-encabezado-titulo">Conexión</h2>
          {cambioPendiente && <p className="texto-explicativo">La verificación usa {direccionGuardada}.</p>}
          <p role="status">Estado: <strong>{estado}</strong></p>
          {(data || latencia !== null || statusCode !== null) && (
            <dl className="estado-servidor-diagnostico">
              {data && <><dt>Mensaje</dt><dd>{data.mensaje}</dd><dt>Versión</dt><dd>{data.version}</dd></>}
              {latencia !== null && <><dt>Latencia</dt><dd>{latencia} ms</dd></>}
              {statusCode !== null && <><dt>Código HTTP</dt><dd>{statusCode}</dd></>}
            </dl>
          )}
          {error && <MensajeError mensaje={error} />}
          <button type="button" className="boton boton--secundario" onClick={verificar} disabled={loading || operacion === "guardar"}>
            Verificar conexión
          </button>
        </section>
      </div>
    </>
  );
}

export default EstadoServidorPantalla;
