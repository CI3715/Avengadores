// DetalleGrupoPantalla.tsx — Detalle de un grupo (Entrega 6, RF-COM-02, RF-COM-04, RF-COM-05, RF-COM-08):
// total gastado, balances de cada miembro (positivo le deben, negativo debe; suman exactamente 0,00), gastos compartidos con
// su división (y la parte que lleva redondeo), integrantes y, si eres administrador, "Invitar amigo".
// Entrega 7: arriba de los balances va "Mi cuenta para este grupo", donde eliges la cuenta personal que recibe tu parte.
// Sin conexión se muestra la última copia guardada del grupo con la franja "Sin conexión: mostrando datos guardados";
// los gastos nuevos quedan "Pendiente de envío" (con borde punteado) y no cambian el balance hasta que el servidor los confirme.
// Si no hay copia guardada, se explica que hace falta conexión. Invitar sigue necesitando conexión.
// Solo un miembro ve el grupo (INV-17): si no lo eres, el servidor responde igual que si el grupo no existiera (ESC-08).
// Todo lo calcula el servidor (y Rust lo deja con formato); aquí solo se muestra.
import { useEffect, useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import AccesoCompartido from "../../componentes/comunes/AccesoCompartido";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import Avatar from "../../componentes/comunes/Avatar";
import Icono from "../../componentes/comunes/Icono";
import FormularioGasto from "./FormularioGasto";
import InvitarAlGrupo from "./InvitarAlGrupo";
import MiCuentaDelGrupo from "./MiCuentaDelGrupo";
import AvisoCopiaLocal from "./AvisoCopiaLocal";
import { useSesion } from "../../hooks/useSesion";
import { useGrupo } from "../../hooks/useGrupo";
import { useAmistades } from "../../hooks/useAmistades";
import { formatearFecha } from "../../utilidades/fechas";
import type { ReglaDivision } from "../../tipos/grupo";
import "../amigos/amigos.css";
import "../sincronizacion/sincronizacion.css";
import "./grupos.css";

const NOMBRE_REGLA: Record<ReglaDivision, string> = {
  PARTES_IGUALES: "Partes iguales",
  PORCENTAJES: "Porcentajes",
  MONTOS_FIJOS: "Montos fijos",
};

interface DetalleGrupoPantallaProps {
  grupoId: string;
  onVolver: () => void;        // regresa a "Grupos"
  onIrAMisCuentas: () => void;
  onIrASincronizacion: () => void;
}

function DetalleGrupoPantalla({ grupoId, onVolver, onIrAMisCuentas, onIrASincronizacion }: DetalleGrupoPantallaProps) {
  const { estado, usuario, sesionVencida, abrirVentana, comprobarSesion } = useSesion();
  const conSesion = estado === "activa" && usuario !== null;
  // Con la sesión guardada pero sin conexión, igual se intenta abrir la copia guardada del grupo
  const verGrupo = conSesion || estado === "sin-conexion";
  const { detalle, cargando, error, cola, recargar, invitar, registrarGasto } = useGrupo(grupoId, verGrupo);
  const amistades = useAmistades(conSesion); // amigos para invitar (solo el administrador)

  const [nuevoGasto, setNuevoGasto] = useState(false);
  const [invitando, setInvitando] = useState(false);
  const [aviso, setAviso] = useState<string | null>(null);

  useEffect(() => {
    if (!aviso) return;
    const temporizador = window.setTimeout(() => setAviso(null), 4500);
    return () => window.clearTimeout(temporizador);
  }, [aviso]);

  // El servidor no respondió y no hay copia guardada de este grupo
  const sinCopia = !detalle && error?.campo === "servidor";
  const noEncontrado = error?.campo === "no_encontrado";
  // Se está mostrando la última copia guardada (no son datos en tiempo real)
  const esCopia = detalle?.es_copia_local ?? false;

  // Gastos de este grupo en la cola del dispositivo
  const porEnviar = cola.filter((gasto) => gasto.estado === "PENDIENTE");
  const rechazados = cola.filter((gasto) => gasto.estado === "FALLIDO");

  // "Reintentar": si la sesión no se pudo comprobar, se comprueba de nuevo; y se vuelve a pedir el grupo
  function reintentar() {
    if (estado === "sin-conexion") comprobarSesion();
    recargar();
  }

  // Datos de la cabecera
  const admin = detalle?.miembros.find((m) => m.es_admin);
  const soyAdmin = Boolean(detalle && usuario && admin?.username === usuario.nombre_de_usuario);
  const subtitulo = detalle
    ? [detalle.grupo.actividad, detalle.grupo.moneda, admin ? `Administra @${admin.username}` : null]
        .filter(Boolean)
        .join(" · ")
    : undefined;

  // Amigos que todavía no son miembros (para la ventana "Invitar a un amigo")
  const amigosParaInvitar = (amistades.listado?.amigos ?? []).filter(
    (amigo) => !detalle?.miembros.some((m) => m.usuario_id === amigo.usuario_id),
  );

  let contenido;
  if (estado === "comprobando") {
    contenido = <p className="amigos-cargando">Comprobando tu sesión…</p>;
  } else if (!verGrupo) {
    contenido = (
      <AccesoCompartido
        tipo={sesionVencida ? "vencida" : "sin-sesion"}
        titulo="Inicia sesión"
        descripcion="Necesitas una sesión para ver los datos compartidos."
        onIniciarSesion={() => abrirVentana("iniciar-sesion")}
        onReintentar={comprobarSesion}
        onIrAMisCuentas={onIrAMisCuentas}
      />
    );
  } else if (sinCopia) {
    // Sin conexión y sin copia: no se inventan datos
    contenido = (
      <AccesoCompartido
        tipo="sin-conexion"
        titulo="Este grupo no está guardado en este dispositivo"
        descripcion="Para verlo sin conexión, ábrelo antes con conexión y así quedará una copia guardada. Tus cuentas, movimientos y tasas siguen disponibles."
        onIniciarSesion={() => abrirVentana("iniciar-sesion")}
        onReintentar={reintentar}
        onIrAMisCuentas={onIrAMisCuentas}
      />
    );
  } else if (noEncontrado) {
    // Misma respuesta si el grupo no existe o si no eres miembro (ESC-08)
    contenido = (
      <section className="tarjeta">
        <EstadoVacio
          titulo="Grupo no encontrado"
          descripcion="No existe o no eres miembro."
          accion={
            <button type="button" className="boton boton--primario" onClick={onVolver}>
              Mis grupos
            </button>
          }
        />
      </section>
    );
  } else if (!detalle) {
    contenido = (
      <>
        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}
        {cargando && <p className="amigos-cargando">Cargando el grupo…</p>}
      </>
    );
  } else {
    contenido = (
      <>
        {aviso && (
          <p className="aviso-exito" role="status">
            <Icono nombre="check" tamano={16} />
            {aviso}
          </p>
        )}
        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}
        {esCopia && (
          <AvisoCopiaLocal
            actualizadoEn={detalle.actualizado_en}
            texto="Los gastos nuevos quedarán pendientes de envío. El balance del grupo se actualizará cuando el servidor los confirme."
            onReintentar={reintentar}
          />
        )}

        {/* Total gastado en el grupo, con los integrantes a la derecha */}
        <section className="grupo-total">
          <div>
            <small>Total gastado en este grupo</small>
            <strong className="monto">
              {detalle.total_gastado_formateado} {detalle.grupo.moneda}
            </strong>
            <p>
              {detalle.gastos.length} {detalle.gastos.length === 1 ? "gasto compartido" : "gastos compartidos"} ·{" "}
              {detalle.miembros.length} {detalle.miembros.length === 1 ? "integrante aceptado" : "integrantes aceptados"}
            </p>
          </div>
          <div className="avatares-apilados">
            {detalle.miembros.slice(0, 4).map((m) => (
              <Avatar key={m.usuario_id} nombre={m.nombre_visible} />
            ))}
          </div>
        </section>

        <div className="grupo-columnas">
          <div className="amigos-columna">
            {/* Cuenta personal donde se registra tu parte (solo en este dispositivo) */}
            <MiCuentaDelGrupo
              grupoId={detalle.grupo.id}
              nombreGrupo={detalle.grupo.nombre}
              moneda={detalle.grupo.moneda}
              onAviso={setAviso}
              onIrAMisCuentas={onIrAMisCuentas}
              onIrASincronizacion={onIrASincronizacion}
            />

            {/* Balances */}
            <section className="tarjeta tarjeta-amigos">
              <header className="tarjeta-encabezado">
                <div>
                  <h2 className="tarjeta-encabezado-titulo">Balances del grupo</h2>
                  <p className="tarjeta-encabezado-subtitulo">Lo que cada persona pagó menos lo que le corresponde.</p>
                </div>
                <span className="suma-cero">
                  <Icono nombre="check" tamano={14} />
                  Suma {detalle.suma_balances_formateada}
                </span>
              </header>

              <ul className="lista-personas">
                {detalle.balances.map((b) => (
                  <li key={b.usuario_id} className="balance-fila">
                    <Avatar nombre={b.nombre_visible} />
                    <span className="balance-persona">
                      <strong>{b.nombre_visible}</strong>
                      <small>{b.signo === "positivo" ? "Le deben" : b.signo === "negativo" ? "Debe" : "Al día"}</small>
                    </span>
                    <span className="balance-barra" title={`Pagó ${b.pagado_formateado} · Le corresponde ${b.le_corresponde_formateado}`}>
                      <i className={`balance-barra--${b.signo}`} style={{ width: `${b.proporcion_barra}%` }} />
                    </span>
                    <strong className={`balance-valor monto balance-valor--${b.signo}`}>
                      {b.balance_formateado} {detalle.grupo.moneda}
                    </strong>
                  </li>
                ))}
              </ul>

              <p className="nota-balances">
                <Icono nombre="info" tamano={15} />
                Los balances positivos significan «le deben»; los negativos, «debe». No se realizan pagos ni liquidaciones aquí.
              </p>
            </section>

            {/* Gastos compartidos */}
            <section className="tarjeta tarjeta-amigos">
              <header className="tarjeta-encabezado">
                <div>
                  <h2 className="tarjeta-encabezado-titulo">
                    Gastos compartidos <span className="contador">{detalle.gastos.length}</span>
                  </h2>
                  <p className="tarjeta-encabezado-subtitulo">Las participaciones siempre suman exactamente el gasto.</p>
                </div>
                <button type="button" className="boton boton--secundario boton-chico" onClick={() => setNuevoGasto(true)}>
                  <Icono nombre="mas" tamano={15} />
                  Nuevo gasto
                </button>
              </header>

              {/* Gastos de este grupo que el servidor rechazó: se revisan en Sincronización */}
              {rechazados.length > 0 && (
                <div className="aviso-partes-grupo">
                  <Icono nombre="alerta" tamano={17} />
                  <p>
                    <strong>
                      {rechazados.length === 1
                        ? "1 gasto de este grupo no se pudo enviar."
                        : `${rechazados.length} gastos de este grupo no se pudieron enviar.`}
                    </strong>{" "}
                    Revisa el motivo en Sincronización.
                  </p>
                  <button type="button" className="boton boton--secundario boton-chico" onClick={onIrASincronizacion}>
                    Ver en Sincronización
                  </button>
                </div>
              )}

              {/* Gastos guardados sin conexión: punteados, todavía no cuentan en el balance */}
              {porEnviar.map((gasto) => (
                <div key={gasto.id} className="gasto-en-cola">
                  <span className="gasto-icono">
                    <Icono nombre="recargar" tamano={18} />
                  </span>
                  <span className="gasto-titulo">
                    <strong>{gasto.concepto}</strong>
                    <small>{formatearFecha(gasto.fecha)} · Se enviará cuando vuelva la conexión</small>
                  </span>
                  <span className="etiqueta-bandeja etiqueta-bandeja--envio">Pendiente de envío</span>
                  <strong className="gasto-total monto">
                    {gasto.monto_formateado} {gasto.moneda}
                  </strong>
                </div>
              ))}

              {detalle.gastos.length === 0 && porEnviar.length === 0 ? (
                <EstadoVacio
                  titulo="Aún no hay gastos"
                  descripcion="Registra el primer gasto compartido de este grupo."
                  accion={
                    <button type="button" className="boton boton--primario" onClick={() => setNuevoGasto(true)}>
                      Añadir gasto
                    </button>
                  }
                />
              ) : (
                <div>
                  {detalle.gastos.map((gasto) => (
                    // Cada gasto se despliega para ver cómo se dividió
                    <details key={gasto.id} className="gasto-registro">
                      <summary>
                        <span className="gasto-icono">
                          <Icono nombre="recibo" tamano={19} />
                        </span>
                        <span className="gasto-titulo">
                          <strong>{gasto.concepto}</strong>
                          <small>
                            Pagó {gasto.pagado_por_nombre} · {formatearFecha(gasto.fecha)} · {NOMBRE_REGLA[gasto.regla]}
                          </small>
                        </span>
                        <strong className="gasto-total monto">
                          {gasto.monto_formateado} {detalle.grupo.moneda}
                        </strong>
                        <Icono nombre="abajo" tamano={16} className="gasto-flecha" />
                      </summary>
                      <div className="gasto-division">
                        <p className="gasto-division-titulo">Detalle de la división</p>
                        {gasto.divisiones.map((parte) => (
                          <div key={parte.usuario_id} className="gasto-division-fila">
                            <span>
                              {parte.nombre_visible} <small>@{parte.username}</small>
                            </span>
                            <span className="gasto-division-monto">
                              {parte.porcentaje_formateado && <small>{parte.porcentaje_formateado} %</small>}
                              <strong className="monto">
                                {parte.monto_formateado} {detalle.grupo.moneda}
                              </strong>
                              {parte.incluye_redondeo && <em>Incluye ajuste de redondeo</em>}
                            </span>
                          </div>
                        ))}
                      </div>
                    </details>
                  ))}
                </div>
              )}
            </section>
          </div>

          {/* Lateral: integrantes y nota de privacidad */}
          <aside className="amigos-columna">
            <section className="tarjeta tarjeta-amigos">
              <header className="tarjeta-encabezado">
                <div>
                  <h2 className="tarjeta-encabezado-titulo">Integrantes</h2>
                  <p className="tarjeta-encabezado-subtitulo">Personas con acceso al grupo</p>
                </div>
              </header>
              <ul className="lista-personas">
                {detalle.miembros.map((m) => (
                  <li key={m.usuario_id} className="persona-fila">
                    <Avatar nombre={m.nombre_visible} />
                    <span className="persona-datos">
                      <strong>{m.nombre_visible}</strong>
                      <small>@{m.username}</small>
                    </span>
                    {m.es_admin && <span className="etiqueta-amigos">Admin</span>}
                  </li>
                ))}
              </ul>
              {/* Invitar no se guarda para después: sin conexión queda desactivado */}
              {soyAdmin && (
                <button
                  type="button"
                  className="boton boton--secundario boton-chico boton-bloque"
                  onClick={() => setInvitando(true)}
                  disabled={esCopia}
                >
                  <Icono nombre="mas" tamano={15} />
                  {esCopia ? "Invitar requiere conexión" : "Invitar amigo"}
                </button>
              )}
            </section>

            <div className="nota-privacidad-grupo">
              <Icono nombre="escudo" tamano={23} />
              <h3>Privacidad compartida</h3>
              <p>Solo quienes aceptaron la invitación pueden consultar los gastos y balances de este grupo.</p>
            </div>
          </aside>
        </div>
      </>
    );
  }

  return (
    <>
      <CabeceraPagina titulo={detalle?.grupo.nombre ?? "Grupo"} subtitulo={subtitulo} />

      <div className="page-contenido">
        {/* Volver a la izquierda y "Añadir gasto" a la derecha */}
        <div className="detalle-barra">
          <button type="button" className="boton-volver" onClick={onVolver}>
            <Icono nombre="volver" />
            Volver a grupos
          </button>
          {detalle && verGrupo && (
            <button type="button" className="boton boton--primario" onClick={() => setNuevoGasto(true)}>
              <Icono nombre="mas" />
              Añadir gasto
            </button>
          )}
        </div>

        {contenido}
      </div>

      {nuevoGasto && detalle && (
        <FormularioGasto
          grupo={detalle}
          miUsuario={usuario?.nombre_de_usuario ?? ""}
          sinConexion={esCopia}
          onRegistrar={async (payload) => {
            const resultado = await registrarGasto(payload);
            setAviso(
              resultado === "en-cola"
                ? "Gasto guardado en este dispositivo. Se enviará cuando vuelva la conexión."
                : "Gasto registrado. Las partes y los balances cuadran exactamente.",
            );
          }}
          onCerrar={() => setNuevoGasto(false)}
        />
      )}

      {invitando && detalle && (
        <InvitarAlGrupo
          nombreGrupo={detalle.grupo.nombre}
          amigos={amigosParaInvitar}
          onInvitar={invitar}
          onInvitado={(amigo) =>
            setAviso(`Invitación enviada a @${amigo.username}. Verá el grupo cuando la acepte.`)
          }
          onCerrar={() => setInvitando(false)}
        />
      )}
    </>
  );
}

export default DetalleGrupoPantalla
