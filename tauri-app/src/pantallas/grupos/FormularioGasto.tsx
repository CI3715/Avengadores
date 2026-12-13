// FormularioGasto.tsx — Ventana "Dividir un gasto" (Entrega 6, RF-COM-04, RF-COM-05): concepto, monto en la moneda del grupo,
// fecha, quién pagó, regla de división (iguales, porcentajes o montos fijos) y participantes (excluir es no marcar).
// Mientras se escribe, muestra EN VIVO cuánto le toca a cada participante y cuál parte lleva residuo; si los porcentajes
// o montos no cuadran, muestra la diferencia exacta y no deja guardar. Ese cálculo lo hace Rust con decimales exactos
// (previsualizar_division); al guardar, el servidor vuelve a validar y calcular, y lo que se guarda es lo del servidor.
// Entrega 7: sin conexión (grupo en copia guardada) funciona igual, pero avisa que el gasto se guardará en este dispositivo
// y se enviará cuando vuelva la conexión. Decidir si va a la cola lo hace useGrupo, no esta ventana.
import { useEffect, useRef, useState, type FormEvent } from "react";
import Modal from "../../componentes/comunes/Modal";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import Avatar from "../../componentes/comunes/Avatar";
import Icono from "../../componentes/comunes/Icono";
import { previsualizarDivision } from "../../servicios/gruposServicio";
import { useFechaContable } from "../../hooks/useFechaContable";
import { entradaMontoParaNucleo, limpiarEntradaMonto } from "../../utilidades/entradaMonto";
import type { GrupoDetalleDto, RegistrarGastoPayload, ReglaDivision, VistaPreviaDivisionDto } from "../../tipos/grupo";
import type { ErrorApp } from "../../tipos/errores";
import "../sesion/sesion.css";

type Campo = "concepto" | "monto" | "fecha" | "pagado_por" | "participantes";
const CAMPOS: Campo[] = ["concepto", "monto", "fecha", "pagado_por", "participantes"];
const ID_FORMULARIO = "formulario-gasto";

const REGLAS: { valor: ReglaDivision; etiqueta: string }[] = [
  { valor: "PARTES_IGUALES", etiqueta: "Iguales" },
  { valor: "PORCENTAJES", etiqueta: "Porcentajes" },
  { valor: "MONTOS_FIJOS", etiqueta: "Montos fijos" },
];

// Texto escrito → formato de Rust; vacío o incompleto se envía vacío/null para que la vista previa lo explique
function paraRust(texto: string): string | null {
  if (texto.trim() === "") return null;
  return entradaMontoParaNucleo(texto);
}

interface FormularioGastoProps {
  grupo: GrupoDetalleDto;
  miUsuario: string; // @usuario con sesión: es quien pagó por defecto (vacío si todavía no se sabe)
  sinConexion?: boolean; // el grupo es la copia guardada: el gasto quedará pendiente de envío
  onRegistrar: (payload: RegistrarGastoPayload) => Promise<unknown>;
  onCerrar: () => void;
}

function FormularioGasto({ grupo, miUsuario, sinConexion = false, onRegistrar, onCerrar }: FormularioGastoProps) {
  const miembros = grupo.miembros;
  const moneda = grupo.grupo.moneda;
  const yo = miembros.find((m) => m.username === miUsuario);

  const { fechaContable } = useFechaContable();
  const [concepto, setConcepto] = useState("");
  const [monto, setMonto] = useState("");
  const [fechaEditada, setFechaEditada] = useState<string | null>(null);
  const fecha = fechaEditada ?? fechaContable;
  const [pagadoPor, setPagadoPor] = useState(yo?.usuario_id ?? miembros[0]?.usuario_id ?? "");
  const [regla, setRegla] = useState<ReglaDivision>("PARTES_IGUALES");
  // Participantes marcados: todos al empezar
  const [marcados, setMarcados] = useState<string[]>(miembros.map((m) => m.usuario_id));
  // Lo escrito para cada participante, por regla (así al cambiar de regla no se pierde)
  const [valores, setValores] = useState<Record<ReglaDivision, Record<string, string>>>({
    PARTES_IGUALES: {},
    PORCENTAJES: {},
    MONTOS_FIJOS: {},
  });

  const [vistaPrevia, setVistaPrevia] = useState<VistaPreviaDivisionDto | null>(null);
  const [errores, setErrores] = useState<Partial<Record<Campo, string>>>({});
  const [errorGeneral, setErrorGeneral] = useState<string | null>(null);
  const [guardando, setGuardando] = useState(false);

  // Participantes en el orden de la lista de miembros, con su valor ya en formato de Rust
  const participantes = miembros
    .filter((m) => marcados.includes(m.usuario_id))
    .map((m) => ({
      usuario_id: m.usuario_id,
      username: m.username,
      valor: regla === "PARTES_IGUALES" ? null : paraRust(valores[regla][m.usuario_id] ?? ""),
    }));
  const montoParaRust = paraRust(monto) ?? "";
  // Clave que cambia cuando cambia algo de la división: dispara una nueva vista previa
  const claveDivision = JSON.stringify([montoParaRust, regla, participantes, grupo.grupo.decimales]);

  // Vista previa en vivo: se pide a Rust cada vez que cambia el monto, la regla, los participantes o sus valores.
  // Si llegan respuestas fuera de orden, solo se usa la última pedida.
  const ultimaPeticion = useRef(0);
  useEffect(() => {
    const numero = ++ultimaPeticion.current;
    const [montoTexto, reglaElegida, lista, decimales] = JSON.parse(claveDivision);
    previsualizarDivision({ monto: montoTexto, regla: reglaElegida, participantes: lista }, decimales)
      .then((resultado) => {
        if (numero === ultimaPeticion.current) setVistaPrevia(resultado);
      })
      .catch(() => {
        if (numero === ultimaPeticion.current) setVistaPrevia(null);
      });
  }, [claveDivision]);

  function limpiarErrores() {
    setErrores({});
    setErrorGeneral(null);
  }

  function alternarParticipante(usuarioId: string) {
    setMarcados((actuales) =>
      actuales.includes(usuarioId) ? actuales.filter((id) => id !== usuarioId) : [...actuales, usuarioId],
    );
    limpiarErrores();
  }

  function cambiarValor(usuarioId: string, texto: string) {
    setValores((actuales) => ({
      ...actuales,
      [regla]: { ...actuales[regla], [usuarioId]: limpiarEntradaMonto(texto) },
    }));
    limpiarErrores();
  }

  async function enviar(evento: FormEvent) {
    evento.preventDefault();
    limpiarErrores();
    setGuardando(true);
    try {
      await onRegistrar({
        grupo_id: grupo.grupo.id,
        concepto: concepto.trim(),
        monto: montoParaRust,
        fecha,
        pagado_por: pagadoPor,
        regla,
        participantes: participantes.map(({ usuario_id, valor }) => ({ usuario_id, valor })),
      });
      onCerrar();
    } catch (e) {
      const error = e as ErrorApp;
      if (error.campo && (CAMPOS as string[]).includes(error.campo)) {
        setErrores({ [error.campo]: error.mensaje });
      } else {
        setErrorGeneral(error.mensaje);
      }
    } finally {
      setGuardando(false);
    }
  }

  // Parte calculada de cada participante (para mostrarla en su fila)
  const parteDe = (usuarioId: string) => vistaPrevia?.partes.find((p) => p.usuario_id === usuarioId);

  const pie = (
    <>
      <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={guardando}>
        Cancelar
      </button>
      <button
        type="submit"
        form={ID_FORMULARIO}
        className="boton boton--primario"
        disabled={guardando || !vistaPrevia?.valida}
      >
        {guardando ? "Guardando…" : sinConexion ? "Guardar para enviar después" : "Guardar gasto compartido"}
        {!guardando && <Icono nombre="siguiente" tamano={16} />}
      </button>
    </>
  );

  return (
    <Modal
      clase="modal--sesion modal--ancho"
      etiqueta="Gasto compartido"
      titulo="Dividir un gasto"
      subtitulo={`Regístralo en ${grupo.grupo.nombre} · ${moneda}. Previsualiza cada céntimo antes de confirmar.`}
      onCerrar={onCerrar}
      pie={pie}
      bloqueado={guardando}
    >
      <form id={ID_FORMULARIO} className="formulario-sesion" onSubmit={enviar} noValidate>
        {sinConexion && (
          <p className="aviso-formulario-sin-conexion">
            <Icono nombre="sin-conexion" tamano={17} />
            <span>
              <strong>Sin conexión.</strong> El gasto se guardará en este dispositivo y se enviará cuando vuelva la conexión.
              El balance del grupo no cambia hasta que el servidor lo confirme.
            </span>
          </p>
        )}
        {errorGeneral && <MensajeError mensaje={errorGeneral} />}

        <CampoFormulario etiqueta="Concepto" htmlFor="gasto-concepto" error={errores.concepto}>
          <input
            id="gasto-concepto"
            type="text"
            placeholder="Ej. Comida del sábado"
            value={concepto}
            onChange={(e) => {
              setConcepto(e.target.value);
              limpiarErrores();
            }}
            disabled={guardando}
            autoFocus
          />
        </CampoFormulario>

        <div className="formulario-dos-columnas">
          <CampoFormulario etiqueta={`Monto (${moneda})`} htmlFor="gasto-monto" error={errores.monto}>
            <input
              id="gasto-monto"
              type="text"
              inputMode="decimal"
              className="monto"
              placeholder="100,00"
              value={monto}
              onChange={(e) => {
                setMonto(limpiarEntradaMonto(e.target.value));
                limpiarErrores();
              }}
              disabled={guardando}
            />
          </CampoFormulario>

          <CampoFormulario etiqueta="Fecha" htmlFor="gasto-fecha" error={errores.fecha}>
            <input
              id="gasto-fecha"
              type="date"
              value={fecha}
              onChange={(e) => {
                setFechaEditada(e.target.value);
                limpiarErrores();
              }}
              disabled={guardando}
            />
          </CampoFormulario>
        </div>

        <CampoFormulario etiqueta="¿Quién pagó?" htmlFor="gasto-pagado-por" error={errores.pagado_por}>
          <select
            id="gasto-pagado-por"
            value={pagadoPor}
            onChange={(e) => {
              setPagadoPor(e.target.value);
              limpiarErrores();
            }}
            disabled={guardando}
          >
            {miembros.map((m) => (
              <option key={m.usuario_id} value={m.usuario_id}>
                {m.nombre_visible} (@{m.username})
              </option>
            ))}
          </select>
        </CampoFormulario>

        {/* Regla de división en pestañas */}
        <div className="campo">
          <span className="campo-etiqueta">¿Cómo se divide?</span>
          <div className="pestanas-sesion pestanas-division" role="tablist">
            {REGLAS.map((opcion) => (
              <button
                key={opcion.valor}
                type="button"
                role="tab"
                aria-selected={regla === opcion.valor}
                className={regla === opcion.valor ? "pestana-sesion pestana-sesion--activa" : "pestana-sesion"}
                onClick={() => {
                  setRegla(opcion.valor);
                  limpiarErrores();
                }}
                disabled={guardando}
              >
                {opcion.etiqueta}
              </button>
            ))}
          </div>
        </div>

        {/* Participantes: casilla, persona y, a la derecha, "Auto", su campo (% o monto) o "Excluido" */}
        <div className="campo">
          <span className="campo-etiqueta">
            Participantes <small className="etiqueta-secundaria">· Puedes excluir a quien no corresponda</small>
          </span>
          {errores.participantes && <p className="error-formulario">{errores.participantes}</p>}
          <div className="participantes-gasto">
            {miembros.map((m) => {
              const marcado = marcados.includes(m.usuario_id);
              return (
                <div key={m.usuario_id} className="participante-gasto">
                  <label className="participante-gasto-persona">
                    <input
                      type="checkbox"
                      checked={marcado}
                      onChange={() => alternarParticipante(m.usuario_id)}
                      disabled={guardando}
                    />
                    <Avatar nombre={m.nombre_visible} tamano="chico" />
                    <span className="persona-datos">
                      <strong>{m.nombre_visible}</strong>
                      <small>@{m.username}</small>
                    </span>
                  </label>
                  <div className="participante-gasto-valor">
                    {!marcado ? (
                      <span className="participante-excluido">Excluido</span>
                    ) : regla === "PARTES_IGUALES" ? (
                      <span className="participante-auto">Auto</span>
                    ) : (
                      <div className="campo-con-sufijo">
                        <input
                          type="text"
                          inputMode="decimal"
                          className="monto"
                          aria-label={`${regla === "PORCENTAJES" ? "Porcentaje" : "Monto"} de ${m.nombre_visible}`}
                          placeholder="0,00"
                          value={valores[regla][m.usuario_id] ?? ""}
                          onChange={(e) => cambiarValor(m.usuario_id, e.target.value)}
                          disabled={guardando}
                        />
                        <span>{regla === "PORCENTAJES" ? "%" : moneda}</span>
                      </div>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        </div>

        {/* Vista previa en vivo */}
        {vistaPrevia && (
          <div className={vistaPrevia.valida ? "vista-previa" : "vista-previa vista-previa--alerta"} aria-live="polite">
            {vistaPrevia.valida ? (
              <>
                <p className="vista-previa-titulo">
                  <Icono nombre="check" tamano={17} />
                  <strong>División exacta</strong>
                  <span>La suma coincide con el gasto</span>
                </p>
                {participantes.map((p) => {
                  const parte = parteDe(p.usuario_id);
                  const miembro = miembros.find((m) => m.usuario_id === p.usuario_id);
                  if (!parte || !miembro) return null;
                  return (
                    <p key={p.usuario_id} className="vista-previa-parte">
                      <span>{miembro.nombre_visible}</span>
                      <strong className="monto">
                        {parte.monto_formateado} {moneda}
                      </strong>
                      {parte.incluye_redondeo && <small>+ 0,01 por redondeo</small>}
                    </p>
                  );
                })}
                <p className="vista-previa-total">
                  <span>Total asignado</span>
                  <strong className="monto">
                    {vistaPrevia.total_formateado} {moneda}
                  </strong>
                </p>
              </>
            ) : (
              <p className="vista-previa-aviso">
                <Icono nombre="alerta" tamano={18} />
                <span>{vistaPrevia.mensaje}</span>
              </p>
            )}
          </div>
        )}
      </form>
    </Modal>
  );
}

export default FormularioGasto
