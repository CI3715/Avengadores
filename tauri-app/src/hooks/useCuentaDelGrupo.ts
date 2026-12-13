// useCuentaDelGrupo.ts — Hook de la tarjeta "Mi cuenta para este grupo" del detalle de un grupo (Entrega 7, RF-COM-10).
// Carga desde este dispositivo:
//  - las cuentas que sirven para el grupo (activas y de su misma moneda; ese filtro lo hace Rust),
//  - la cuenta elegida para el grupo (null si todavía no se eligió),
//  - las partes de este grupo que ya llegaron y esperan una cuenta.
// Expone elegir la cuenta: Rust la guarda solo aquí (el servidor nunca la conoce) y aplica en ese momento las partes pendientes.
// Se recarga sola cuando la sincronización trae partes nuevas.
import { useCallback, useLayoutEffect, useState } from "react";
import { configurarCategoriaGrupo, obtenerCategoriaGrupo } from "../servicios/gruposServicio";
import {
  asociarCuentaGrupo,
  cuentasParaGrupo,
  listarPartesPendientes,
  obtenerCuentaGrupo,
} from "../servicios/sincronizacionServicio";
import { useAlCambiarLibro } from "./useCambiosLibro";
import { useSesion } from "./useSesion";
import { useSincronizacion } from "./useSincronizacion";
import { useUltimaConsulta } from "./useUltimaConsulta";
import type { CuentaDto } from "../tipos/cuenta";
import type { PartePendienteDto } from "../tipos/sincronizacion";
import type { ErrorApp } from "../tipos/errores";

// moneda: la del grupo; null mientras el grupo todavía no se cargó
export function useCuentaDelGrupo(grupoId: string, moneda: string | null) {
  const { usuario } = useSesion();
  const { avisarCambioLocal, refrescarEstado } = useSincronizacion();
  const ambito = `${usuario?.nombre_de_usuario ?? ""}:${grupoId}`;
  const iniciarConsulta = useUltimaConsulta(moneda ? `${ambito}:${moneda}` : false);
  const iniciarConsultaCategoria = useUltimaConsulta(ambito);
  const [cuentas, setCuentas] = useState<CuentaDto[] | null>(null);
  const [cuentaId, setCuentaId] = useState<string | null>(null);
  const [partes, setPartes] = useState<PartePendienteDto[]>([]);
  const [error, setError] = useState<ErrorApp | null>(null);
  const [categoriaId, setCategoriaId] = useState<string | null>(null);
  const [errorCategoria, setErrorCategoria] = useState<ErrorApp | null>(null);

  const recargar = useCallback(async () => {
    const esUltima = iniciarConsulta();
    if (!moneda || !esUltima()) return;
    setError(null);
    try {
      const [disponibles, elegida, pendientes] = await Promise.all([
        cuentasParaGrupo(moneda),
        obtenerCuentaGrupo(grupoId),
        listarPartesPendientes(),
      ]);
      if (!esUltima()) return;
      setCuentas(disponibles);
      setCuentaId(elegida);
      // De la bandeja general solo se muestran las partes de este grupo
      setPartes(pendientes.filter((parte) => parte.grupo_id === grupoId));
    } catch (e) {
      if (esUltima()) setError(e as ErrorApp);
    }
  }, [grupoId, iniciarConsulta, moneda]);

  useLayoutEffect(() => {
    setCuentas(null);
    setCuentaId(null);
    setPartes([]);
    setError(null);
    recargar();
  }, [recargar]);

  // La preferencia local se puede consultar incluso si aún no se ha elegido una cuenta.
  const recargarCategoria = useCallback(async () => {
    const esUltima = iniciarConsultaCategoria();
    if (!esUltima()) return;
    setErrorCategoria(null);
    try {
      const preferencia = await obtenerCategoriaGrupo(grupoId);
      if (esUltima()) setCategoriaId(preferencia.categoria_id);
    } catch (e) {
      if (esUltima()) setErrorCategoria(e as ErrorApp);
    }
  }, [grupoId, iniciarConsultaCategoria]);

  useLayoutEffect(() => {
    setCategoriaId(null);
    recargarCategoria();
  }, [recargarCategoria]);

  async function elegirCategoria(nuevaCategoriaId: string | null) {
    const preferencia = await configurarCategoriaGrupo({ grupoId, categoriaId: nuevaCategoriaId });
    const esUltima = iniciarConsultaCategoria();
    if (esUltima()) {
      setErrorCategoria(null);
      setCategoriaId(preferencia.categoria_id);
    }
  }

  // Si la sincronización trajo partes de este grupo, se actualiza el aviso
  useAlCambiarLibro(recargar, "compartido");

  // Elige o cambia la cuenta. Devuelve cuántas partes pendientes se aplicaron en ese momento.
  // Lanza ErrorApp si Rust no acepta la cuenta (por ejemplo, de otra moneda).
  const elegir = useCallback(
    async (nuevaCuentaId: string): Promise<number> => {
      const aplicadas = await asociarCuentaGrupo(grupoId, nuevaCuentaId);
      if (aplicadas > 0) {
        // Llegaron movimientos al libro: se recargan Mis cuentas, el detalle, Patrimonio y este aviso
        avisarCambioLocal();
      } else {
        await recargar();
      }
      await refrescarEstado();
      return aplicadas;
    },
    [grupoId, avisarCambioLocal, recargar, refrescarEstado],
  );

  return {
    cuentas, cuentaId, partes, error, recargar, elegir,
    categoriaId, errorCategoria, recargarCategoria, elegirCategoria,
  };
}
