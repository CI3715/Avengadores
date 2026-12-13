import { useState, type FormEvent } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import Modal from "../../componentes/comunes/Modal";
import type { ErrorApp } from "../../tipos/errores";
import type {
  ConfiguracionSincronizacionPersonalDto,
  ConfigurarSincronizacionPersonalPayload,
  TipoDestinoSincronizacionPersonal,
} from "../../tipos/sincronizacionPersonal";
import { esUrlGitValida } from "../../utilidades/destinoSincronizacionPersonal";
import { mensajeContrasenaRespaldo } from "../../utilidades/mensajesRespaldo";
import SelectorRuta from "./SelectorRuta";
import { validarContrasenaNueva } from "./validarContrasenaNueva";

const ID_FORMULARIO = "formulario-destino-sincronizacion";
type ErroresDestino = Partial<Record<"ruta_destino" | "url_git" | "rama_git" | "frase_paso" | "credenciales_git" | "borrar_credenciales_git" | "general", string>>;

interface FormularioDestinoProps {
  configuracion: ConfiguracionSincronizacionPersonalDto;
  onGuardar: (payload: ConfigurarSincronizacionPersonalPayload) => Promise<void>;
  onCerrar: () => void;
}

function FormularioDestinoSincronizacion({ configuracion, onGuardar, onCerrar }: FormularioDestinoProps) {
  const [tipo, setTipo] = useState<TipoDestinoSincronizacionPersonal>(configuracion.tipo_destino || "GIT");
  const [ruta, setRuta] = useState(configuracion.ruta_destino || null);
  const [url, setUrl] = useState(() => {
    const guardada = configuracion.tipo_destino === "GIT" ? configuracion.url_git ?? "" : "";
    return esUrlGitValida(guardada) ? guardada : "";
  });
  const [rama, setRama] = useState(configuracion.tipo_destino === "GIT" ? configuracion.rama_git || "main" : "main");
  const [frase, setFrase] = useState("");
  const [credencial, setCredencial] = useState("");
  const [editarFrase, setEditarFrase] = useState(false);
  const [borrarCredencial, setBorrarCredencial] = useState(false);
  const [errores, setErrores] = useState<ErroresDestino>({});
  const [ocupacion, setOcupacion] = useState<"selector" | "guardar" | null>(null);
  const ocupado = ocupacion !== null;
  const esGit = tipo === "GIT";
  const fraseGuardada = configuracion.tiene_frase_paso;
  const mostrarContrasena = !fraseGuardada || editarFrase;

  function cambiarTipo(nuevoTipo: TipoDestinoSincronizacionPersonal) {
    setTipo(nuevoTipo);
    setRuta(nuevoTipo === configuracion.tipo_destino ? configuracion.ruta_destino || null : null);
    setCredencial("");
    setErrores({});
  }

  async function elegirCarpeta() {
    if (ocupado) return;
    setOcupacion("selector");
    try {
      const seleccion = await open({
        title: esGit ? "Seleccionar carpeta local del repositorio" : "Seleccionar carpeta compartida",
        directory: true,
        multiple: false,
        defaultPath: ruta ?? undefined,
      });
      if (seleccion !== null) {
        setRuta(seleccion);
        setErrores((actuales) => ({ ...actuales, ruta_destino: undefined }));
      }
    } catch {
      setErrores((actuales) => ({ ...actuales, ruta_destino: "No se pudo abrir el selector de carpetas." }));
    } finally {
      setOcupacion(null);
    }
  }

  async function guardar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (ocupado) return;

    const validacion: ErroresDestino = {};
    const direccion = url.trim();
    const ramaGit = rama.trim();
    if (!ruta) validacion.ruta_destino = "Selecciona una carpeta.";
    if (esGit && !esUrlGitValida(direccion)) validacion.url_git = "Indica una URL de Git por HTTPS o SSH, sin credenciales en la dirección.";
    if (esGit && !ramaGit) validacion.rama_git = "Indica la rama del repositorio.";
    if (mostrarContrasena) {
      const errorContrasena = validarContrasenaNueva(frase);
      if (errorContrasena) validacion.frase_paso = errorContrasena;
    }

    setErrores(validacion);
    if (!ruta || Object.keys(validacion).length > 0) return;

    setOcupacion("guardar");
    try {
      await onGuardar({
        tipo_destino: tipo,
        ruta_destino: ruta,
        url_git: esGit ? direccion : null,
        rama_git: esGit ? ramaGit : null,
        frase_paso: mostrarContrasena ? frase : null,
        credenciales_git: esGit && !borrarCredencial ? credencial.trim() || null : null,
        borrar_credenciales_git: borrarCredencial || undefined,
      });
      onCerrar();
    } catch (e) {
      const { campo, mensaje } = e as ErrorApp;
      if (campo === "ruta_destino" || (esGit && (campo === "url_git" || campo === "rama_git"))) {
        setErrores({ [campo]: mensaje });
      } else if (campo === "frase_paso" || campo === "frase_de_paso") {
        const mensajeSeguro = mensajeContrasenaRespaldo(mensaje, "No se pudo guardar la contraseña de sincronización. Intenta de nuevo.");
        setErrores({ [mostrarContrasena ? "frase_paso" : "general"]: mensajeSeguro });
      } else if (campo === "borrar_credenciales_git") {
        setErrores({ borrar_credenciales_git: mensaje });
      } else if (campo === "credenciales_git") {
        if (borrarCredencial) {
          setErrores({ borrar_credenciales_git: "No se pudo eliminar la credencial de Git. Intenta de nuevo." });
        } else {
          setErrores({ [esGit ? campo : "general"]: "No se pudieron guardar las credenciales de Git de forma segura. Intenta de nuevo." });
        }
      } else {
        setErrores({ general: "No se pudo guardar la configuración. Intenta de nuevo." });
      }
    } finally {
      setOcupacion(null);
    }
  }

  return (
    <Modal
      titulo={configuracion.tipo_destino ? "Editar destino" : "Configurar sincronización personal"}
      subtitulo="Elige dónde compartir el libro entre tus propios dispositivos."
      onCerrar={onCerrar}
      bloqueado={ocupado}
      pie={
        <>
          <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={ocupado}>Cancelar</button>
          <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={ocupado}>
            {ocupacion === "guardar" ? "Guardando…" : "Guardar configuración"}
          </button>
        </>
      }
    >
      <form id={ID_FORMULARIO} className="configuracion-formulario-copia" onSubmit={guardar} aria-busy={ocupado} noValidate>
        <fieldset className="configuracion-tipos-copia" disabled={ocupado}>
          <legend className="campo-etiqueta">Tipo de destino</legend>
          <label className="configuracion-tipo-copia">
            <input type="radio" name="tipo-destino" checked={esGit} onChange={() => cambiarTipo("GIT")} autoFocus={esGit} />
            Repositorio Git
          </label>
          <label className="configuracion-tipo-copia">
            <input type="radio" name="tipo-destino" checked={!esGit} onChange={() => cambiarTipo("CARPETA")} autoFocus={!esGit} />
            Carpeta compartida
          </label>
        </fieldset>
        {esGit ? (
          <>
            <CampoFormulario etiqueta="URL del repositorio" htmlFor="destino-url" error={errores.url_git} ayuda="Usa un repositorio bajo tu control.">
              <input
                id="destino-url"
                type="text"
                inputMode="url"
                autoComplete="off"
                spellCheck={false}
                value={url}
                aria-invalid={Boolean(errores.url_git)}
                onChange={(evento) => {
                  setUrl(evento.target.value);
                  setErrores((actuales) => ({ ...actuales, url_git: undefined }));
                }}
                disabled={ocupado}
              />
            </CampoFormulario>
            <CampoFormulario etiqueta="Rama Git" htmlFor="destino-rama" error={errores.rama_git}>
              <input
                id="destino-rama"
                type="text"
                spellCheck={false}
                value={rama}
                aria-invalid={Boolean(errores.rama_git)}
                onChange={(evento) => {
                  setRama(evento.target.value);
                  setErrores((actuales) => ({ ...actuales, rama_git: undefined }));
                }}
                disabled={ocupado}
              />
            </CampoFormulario>
          </>
        ) : (
          <p className="configuracion-descripcion">Puedes usar una carpeta sincronizada por Syncthing, Dropbox o un servicio similar.</p>
        )}
        <SelectorRuta
          id="destino-carpeta"
          etiqueta={esGit ? "Carpeta local del repositorio" : "Ruta de la carpeta compartida"}
          accion="Elegir carpeta"
          textoSinSeleccion="Ninguna carpeta seleccionada"
          ruta={ruta}
          error={errores.ruta_destino}
          ocupado={ocupado}
          onElegir={elegirCarpeta}
        />
        {esGit && (
          <CampoFormulario
            etiqueta="Credencial de Git (opcional)"
            htmlFor="destino-credencial"
            error={errores.credenciales_git}
            ayuda={borrarCredencial ? undefined : configuracion.tiene_credenciales_git
              ? "Deja este campo vacío para conservar la credencial guardada."
              : "Escribe el token si tu repositorio lo requiere."}
          >
            <input
              id="destino-credencial"
              type="password"
              autoComplete="off"
              value={credencial}
              aria-invalid={Boolean(errores.credenciales_git)}
              onChange={(evento) => {
                setCredencial(evento.target.value);
                setErrores((actuales) => ({ ...actuales, credenciales_git: undefined }));
              }}
              disabled={ocupado || borrarCredencial}
            />
          </CampoFormulario>
        )}
        {configuracion.tiene_credenciales_git && (
          <div className="campo">
            <label className="casilla">
              <input
                type="checkbox"
                checked={borrarCredencial}
                disabled={ocupado}
                aria-invalid={Boolean(errores.borrar_credenciales_git)}
                onChange={(evento) => {
                  setBorrarCredencial(evento.target.checked);
                  setCredencial("");
                  setErrores((actuales) => ({ ...actuales, borrar_credenciales_git: undefined, credenciales_git: undefined }));
                }}
              />
              Eliminar la credencial Git guardada
            </label>
            {errores.borrar_credenciales_git && <MensajeError mensaje={errores.borrar_credenciales_git} />}
          </div>
        )}
        {fraseGuardada && (
          <label className="casilla">
            <input
              type="checkbox"
              checked={editarFrase}
              disabled={ocupado}
              onChange={(evento) => {
                setEditarFrase(evento.target.checked);
                setFrase("");
                setErrores((actuales) => ({ ...actuales, frase_paso: undefined, general: undefined }));
              }}
            />
            Cambiar la contraseña guardada
          </label>
        )}
        {mostrarContrasena && (
          <CampoFormulario
            etiqueta={fraseGuardada ? "Nueva contraseña de sincronización" : "Contraseña de sincronización"}
            htmlFor="destino-frase"
            error={errores.frase_paso}
            ayuda={fraseGuardada
              ? "Mínimo 12 caracteres. Para leer los lotes del destino, usa la contraseña con la que se cifraron."
              : "Mínimo 12 caracteres. Usa la misma contraseña en todos los dispositivos que compartan este libro."}
          >
            <input
              id="destino-frase"
              type="password"
              autoComplete="new-password"
              value={frase}
              aria-invalid={Boolean(errores.frase_paso)}
              onChange={(evento) => {
                setFrase(evento.target.value);
                setErrores((actuales) => ({ ...actuales, frase_paso: undefined }));
              }}
              disabled={ocupado}
            />
          </CampoFormulario>
        )}
        {errores.general && <MensajeError mensaje={errores.general} />}
      </form>
    </Modal>
  );
}

export default FormularioDestinoSincronizacion;
