// MiCuentaDelGrupo.tsx — Tarjeta "Mi cuenta para este grupo" del detalle de un grupo (Entrega 7, RF-COM-10).
// Un selector para elegir la cuenta personal donde se registrará tu parte de cada gasto del grupo.
// Solo aparecen las cuentas que Rust devuelve (activas y de la moneda del grupo); aquí no se filtra ni se convierte nada.
// La elección es privada: se guarda solo en este dispositivo y nunca se envía al servidor (INV-16).
// Si hay partes de este grupo esperando una cuenta, lo avisa ("Tienes 2 partes de «Viaje a Mérida» sin aplicar").
// Si no tienes cuentas en la moneda del grupo, lo explica y ofrece ir a Mis cuentas para crear una.
import { useState } from "react";
import Icono from "../../componentes/comunes/Icono";
import MensajeError from "../../componentes/comunes/MensajeError";
import { useCategorias } from "../../hooks/useCategorias";
import { useCuentaDelGrupo } from "../../hooks/useCuentaDelGrupo";
import { opcionesCategoria } from "../categorias/opcionesCategoria";
import type { ErrorApp } from "../../tipos/errores";

const CATEGORIA_PREDETERMINADA = "cat-otros";

interface MiCuentaDelGrupoProps {
  grupoId: string;
  nombreGrupo: string;
  moneda: string;
  onAviso: (texto: string) => void;
  onIrAMisCuentas: () => void;
  onIrASincronizacion: () => void;
}

function MiCuentaDelGrupo({
  grupoId,
  nombreGrupo,
  moneda,
  onAviso,
  onIrAMisCuentas,
  onIrASincronizacion,
}: MiCuentaDelGrupoProps) {
  const {
    cuentas, cuentaId, partes, error, recargar, elegir,
    categoriaId, errorCategoria, recargarCategoria, elegirCategoria,
  } = useCuentaDelGrupo(grupoId, moneda);
  const {
    categorias, cargando: cargandoCategorias, error: errorCatalogo, recargar: recargarCatalogo,
  } = useCategorias(true);
  const [guardando, setGuardando] = useState(false);
  const [errorGuardar, setErrorGuardar] = useState<string | null>(null);
  const [guardandoCategoria, setGuardandoCategoria] = useState(false);
  const [errorGuardarCategoria, setErrorGuardarCategoria] = useState<string | null>(null);

  async function alElegir(nuevaCuentaId: string) {
    const cuenta = cuentas?.find((c) => c.id === nuevaCuentaId);
    if (!cuenta) return;
    setGuardando(true);
    setErrorGuardar(null);
    try {
      const aplicadas = await elegir(nuevaCuentaId);
      onAviso(
        aplicadas > 0
          ? `Listo: ${aplicadas} ${aplicadas === 1 ? "parte pendiente se aplicó" : "partes pendientes se aplicaron"} en ${cuenta.nombre}.`
          : `Tu parte de los próximos gastos de ${nombreGrupo} se registrará en ${cuenta.nombre}.`,
      );
    } catch (e) {
      setErrorGuardar((e as ErrorApp).mensaje);
    } finally {
      setGuardando(false);
    }
  }

  async function alElegirCategoria(id: string) {
    setGuardandoCategoria(true);
    setErrorGuardarCategoria(null);
    try {
      await elegirCategoria(id === CATEGORIA_PREDETERMINADA ? null : id);
      onAviso("Categoría de futuras cuotas guardada.");
    } catch (e) {
      setErrorGuardarCategoria((e as ErrorApp).mensaje);
    } finally {
      setGuardandoCategoria(false);
    }
  }

  const opcionesGasto = opcionesCategoria(categorias, "gasto");
  const categoriaGuardada = categorias.find((categoria) => categoria.id === categoriaId);
  const valorCategoria = opcionesGasto.some((opcion) => opcion.id === categoriaId) ? categoriaId ?? "" : "";
  const cargandoCategoria = cargandoCategorias || categoriaId === null;
  const preferenciaNoDisponible = !cargandoCategoria && !valorCategoria;

  const sinCuentas = cuentas !== null && cuentas.length === 0;
  // Si la cuenta elegida ya no aparece entre las que sirven, el selector queda sin elección
  const valor = cuentas?.some((c) => c.id === cuentaId) ? (cuentaId as string) : "";
  const cuentaElegida = cuentas?.find((c) => c.id === valor);

  // Qué hacer con las partes pendientes, según lo que falte
  const queHacer = sinCuentas
    ? `Crea una cuenta en ${moneda} para registrarlas.`
    : cuentaElegida
      ? "Se aplicarán al sincronizar."
      : "Elige una cuenta para registrarlas.";

  let contenido;
  if (error) {
    contenido = <MensajeError mensaje={error.mensaje} onReintentar={recargar} />;
  } else if (!cuentas) {
    contenido = <p className="texto-tranquilo">Cargando tus cuentas…</p>;
  } else if (sinCuentas) {
    // Sin cuentas compatibles: no se muestran otras monedas ni se convierte
    contenido = (
      <div className="mi-cuenta-grupo-vacio">
        <p>
          <strong>No tienes cuentas en {moneda}.</strong> Crea una en Mis cuentas para registrar aquí tu parte. No se
          usan cuentas de otras monedas.
        </p>
        <button type="button" className="boton boton--secundario boton-chico" onClick={onIrAMisCuentas}>
          Ir a Mis cuentas
          <Icono nombre="siguiente" tamano={14} />
        </button>
      </div>
    );
  } else {
    contenido = (
      <div className="mi-cuenta-grupo">
        <span className="mi-cuenta-grupo-icono">
          <Icono nombre="billetera" tamano={26} />
        </span>
        <div className="mi-cuenta-grupo-campo">
          <label htmlFor={`cuenta-grupo-${grupoId}`}>Dónde registrar mi parte de los gastos · {moneda}</label>
          <select
            id={`cuenta-grupo-${grupoId}`}
            value={valor}
            onChange={(e) => alElegir(e.target.value)}
            disabled={guardando}
            aria-busy={guardando}
          >
            <option value="" disabled>
              Selecciona una cuenta personal
            </option>
            {cuentas.map((cuenta) => (
              <option key={cuenta.id} value={cuenta.id}>
                {cuenta.nombre} · {cuenta.saldo_formateado}
              </option>
            ))}
          </select>
          {cuentaElegida && (
            <span className="mi-cuenta-grupo-elegida">
              <Icono nombre="check" tamano={14} />
              Tu parte se registra en {cuentaElegida.nombre}
            </span>
          )}
          <small>El cambio aplica a las partes que lleguen desde ahora. Lo que ya se registró se queda en su cuenta.</small>
        </div>
      </div>
    );
  }

  return (
    <section className="tarjeta tarjeta-amigos mi-cuenta-grupo-tarjeta">
      <header className="tarjeta-encabezado">
        <div>
          <h2 className="tarjeta-encabezado-titulo">
            Mi cuenta para este grupo <Icono nombre="candado" tamano={13} className="titulo-candado" />
          </h2>
          <p className="tarjeta-encabezado-subtitulo">La elección es privada y se guarda solo en este dispositivo.</p>
        </div>
      </header>

      {/* Partes de este grupo que ya llegaron y esperan una cuenta */}
      {partes.length > 0 && (
        <div className="aviso-partes-grupo" role="status">
          <Icono nombre="alerta" tamano={17} />
          <p>
            <strong>
              Tienes {partes.length} {partes.length === 1 ? "parte" : "partes"} de «{nombreGrupo}» sin aplicar.
            </strong>{" "}
            {queHacer}
          </p>
          <button type="button" className="boton boton--secundario boton-chico" onClick={onIrASincronizacion}>
            Ver en Sincronización
          </button>
        </div>
      )}

      {errorGuardar && <MensajeError mensaje={errorGuardar} />}
      {contenido}

      <div className="mi-cuenta-grupo mi-cuenta-grupo-categoria">
        <span className="mi-cuenta-grupo-icono">
          <Icono nombre="carpeta" tamano={26} />
        </span>
        <div className="mi-cuenta-grupo-campo">
          <label htmlFor={`categoria-grupo-${grupoId}`}>Categoría para futuras cuotas</label>
          {errorCategoria ? (
            <MensajeError mensaje={errorCategoria.mensaje} onReintentar={recargarCategoria} />
          ) : errorCatalogo ? (
            <MensajeError mensaje={errorCatalogo.mensaje} onReintentar={recargarCatalogo} />
          ) : (
            <select
              id={`categoria-grupo-${grupoId}`}
              value={valorCategoria}
              onChange={(e) => alElegirCategoria(e.target.value)}
              disabled={cargandoCategoria || guardandoCategoria}
              aria-busy={cargandoCategoria || guardandoCategoria}
              aria-describedby={`categoria-grupo-ayuda-${grupoId}`}
            >
              <option value="" disabled>
                {cargandoCategoria ? "Cargando categorías…" : "Selecciona una categoría de gasto"}
              </option>
              {opcionesGasto.map((opcion) => (
                <option key={opcion.id} value={opcion.id}>
                  {opcion.id === CATEGORIA_PREDETERMINADA ? "Otros gastos (predeterminada)" : opcion.etiqueta}
                </option>
              ))}
            </select>
          )}
          <small id={`categoria-grupo-ayuda-${grupoId}`}>
            La elección se guarda en este dispositivo y solo afecta a las próximas cuotas que se registren.
          </small>
          {!errorCategoria && !errorCatalogo && preferenciaNoDisponible && (
            <small role="status">
              {categoriaGuardada?.archivada
                ? `«${categoriaGuardada.nombre}» está archivada.`
                : "La categoría guardada ya no está disponible."}{" "}
              Las próximas cuotas usarán Otros gastos hasta que elijas otra categoría.
            </small>
          )}
          {guardandoCategoria && <small role="status">Guardando categoría…</small>}
          {errorGuardarCategoria && <MensajeError mensaje={errorGuardarCategoria} />}
        </div>
      </div>
    </section>
  );
}

export default MiCuentaDelGrupo
