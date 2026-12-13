#!/usr/bin/env python3
"""Script externo autónomo de auditoría y reconstrucción de saldos (RNF-04).

Lee un respaldo en texto plano en formato NDJSON (`CC_EXPORT_V1`), valida su
integridad estructural e idempotencia, reconstruye los saldos por cuenta y el
patrimonio consolidado a una fecha de corte usando aritmética Decimal exacta,
y emite el resultado en texto legible o en JSON estructurado (`--json`).

No requiere dependencias externas: usa exclusivamente la biblioteca estándar
de Python 3.
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
from datetime import date, datetime, timezone
from decimal import Context, Decimal, InvalidOperation, ROUND_HALF_EVEN, localcontext
import json
from pathlib import Path
import sys
from typing import Any
from uuid import UUID

FORMATO_ESPERADO = "CC_EXPORT_V1"
MAGIC_CIFRADO = b"CCBK"
CONTEXTO_DECIMAL = Context(prec=34, rounding=ROUND_HALF_EVEN)

TIPOS_CUENTA_VALIDOS = {"Efectivo", "Banco", "BilleteraDigital"}
TIPOS_MOVIMIENTO_VALIDOS = {"Ingreso", "Gasto"}
TIPOS_CATEGORIA_VALIDOS = {"ingreso", "gasto"}

CATALOGO_BASE: dict[str, dict[str, Any]] = {
    "VES": {"codigo": "VES", "nombre": "Bolívar", "simbolo": "Bs.", "decimales": 2},
    "USD": {"codigo": "USD", "nombre": "Dólar estadounidense", "simbolo": "$", "decimales": 2},
    "EUR": {"codigo": "EUR", "nombre": "Euro", "simbolo": "€", "decimales": 2},
    "USDT": {"codigo": "USDT", "nombre": "Tether (dólar digital)", "simbolo": "USDT", "decimales": 2},
}


class AuditoriaError(Exception):
    """Error controlado de validación o reconstrucción del respaldo."""


@dataclass(frozen=True)
class EventoNormalizado:
    tipo_evento: str
    id_uuid: UUID
    timestamp_utc: datetime
    dispositivo_origen: str
    datos: dict[str, Any]
    clave_igualdad: tuple[Any, ...]


def _parse_str(obj: dict[str, Any], campo: str, contexto: str) -> str:
    if campo not in obj or not isinstance(obj[campo], str):
        raise AuditoriaError(f"{contexto}: campo '{campo}' debe ser una cadena de texto.")
    return obj[campo]


def _parse_str_opcional(obj: dict[str, Any], campo: str, contexto: str) -> str | None:
    valor = obj.get(campo)
    if valor is None:
        return None
    if not isinstance(valor, str):
        raise AuditoriaError(f"{contexto}: campo '{campo}' debe ser cadena o null.")
    return valor


def _parse_bool(obj: dict[str, Any], campo: str, contexto: str) -> bool:
    if campo not in obj or not isinstance(obj[campo], bool):
        raise AuditoriaError(f"{contexto}: campo '{campo}' debe ser booleano.")
    return obj[campo]


def _parse_int(obj: dict[str, Any], campo: str, contexto: str) -> int:
    if campo not in obj or isinstance(obj[campo], bool) or not isinstance(obj[campo], int):
        raise AuditoriaError(f"{contexto}: campo '{campo}' debe ser entero.")
    return obj[campo]


def _parse_uuid(raw: Any, campo: str, contexto: str) -> UUID:
    if not isinstance(raw, str):
        raise AuditoriaError(f"{contexto}: campo '{campo}' debe ser UUID en cadena.")
    try:
        return UUID(raw)
    except ValueError as exc:
        raise AuditoriaError(f"{contexto}: UUID inválido en '{campo}': {raw}") from exc


def _parse_iso_utc(raw: Any, campo: str, contexto: str) -> datetime:
    if not isinstance(raw, str):
        raise AuditoriaError(f"{contexto}: timestamp '{campo}' debe ser cadena ISO-8601.")
    normalizado = raw[:-1] + "+00:00" if raw.endswith("Z") else raw
    try:
        dt = datetime.fromisoformat(normalizado)
    except ValueError as exc:
        raise AuditoriaError(f"{contexto}: timestamp ISO-8601 inválido en '{campo}': {raw}") from exc
    if dt.tzinfo is None:
        raise AuditoriaError(f"{contexto}: timestamp '{campo}' carece de zona horaria UTC.")
    return dt.astimezone(timezone.utc)


def _parse_fecha(raw: Any, campo: str, contexto: str) -> date:
    if not isinstance(raw, str) or len(raw) != 10:
        raise AuditoriaError(f"{contexto}: fecha '{campo}' debe tener formato YYYY-MM-DD.")
    try:
        return date.fromisoformat(raw)
    except ValueError as exc:
        raise AuditoriaError(f"{contexto}: fecha inválida en '{campo}': {raw}") from exc


def _parse_decimal(raw: Any, campo: str, contexto: str) -> Decimal:
    if isinstance(raw, bool) or not isinstance(raw, (str, int)):
        raise AuditoriaError(f"{contexto}: monto decimal '{campo}' debe serializarse como cadena.")
    texto = str(raw).strip()
    if not texto:
        raise AuditoriaError(f"{contexto}: valor decimal vacío en '{campo}'.")
    try:
        valor = Decimal(texto)
    except InvalidOperation as exc:
        raise AuditoriaError(f"{contexto}: valor decimal inválido en '{campo}': {raw}") from exc
    if not valor.is_finite():
        raise AuditoriaError(f"{contexto}: valor decimal no finito en '{campo}': {raw}")
    return valor


def _parse_monto(obj: dict[str, Any], campo: str, contexto: str) -> tuple[Decimal, str]:
    sub = obj.get(campo)
    if not isinstance(sub, dict):
        raise AuditoriaError(f"{contexto}: campo '{campo}' debe ser un objeto Monto.")
    cantidad = _parse_decimal(sub.get("cantidad"), f"{campo}.cantidad", contexto)
    moneda = _parse_str(sub, "moneda", f"{contexto}.{campo}")
    return cantidad, moneda


def _escala_decimal(valor: Decimal) -> int:
    exp = valor.as_tuple().exponent
    if not isinstance(exp, int):
        return 0
    return -exp if exp < 0 else 0


def _formatear_monto(valor: Decimal, decimales: int) -> str:
    cuanto = Decimal(1).scaleb(-decimales)
    with localcontext(CONTEXTO_DECIMAL):
        redondeado = valor.quantize(cuanto, rounding=ROUND_HALF_EVEN)
        if redondeado == 0:
            redondeado = Decimal(0).quantize(cuanto)
    return f"{redondeado:f}"


def _validar_y_normalizar_evento(linea: str, numero_linea: int) -> EventoNormalizado:
    contexto = f"Línea {numero_linea}"
    if not linea.strip():
        raise AuditoriaError(f"{contexto}: línea vacía inesperada en el NDJSON.")
    try:
        crudo = json.loads(linea)
    except json.JSONDecodeError as exc:
        raise AuditoriaError(f"{contexto}: JSON corrupto o truncado ({exc.msg}).") from exc

    if not isinstance(crudo, dict):
        raise AuditoriaError(f"{contexto}: cada evento debe ser un objeto JSON.")

    tipo = crudo.get("tipo_evento")
    datos = crudo.get("datos")
    if not isinstance(tipo, str) or not isinstance(datos, dict):
        raise AuditoriaError(f"{contexto}: estructura esperada {{\"tipo_evento\": ..., \"datos\": ...}}.")

    id_uuid = _parse_uuid(datos.get("id"), "id", contexto)
    ts_utc = _parse_iso_utc(datos.get("timestamp"), "timestamp", contexto)
    dispositivo = _parse_str(datos, "dispositivo_origen", contexto)

    if tipo == "CuentaCreada":
        cuenta_id = _parse_uuid(datos.get("cuenta_id"), "cuenta_id", contexto)
        nombre = _parse_str(datos, "nombre", contexto)
        tipo_cuenta = _parse_str(datos, "tipo", contexto)
        if tipo_cuenta not in TIPOS_CUENTA_VALIDOS:
            raise AuditoriaError(f"{contexto}: tipo de cuenta inválido '{tipo_cuenta}'.")
        moneda = _parse_str(datos, "moneda", contexto)
        saldo_inicial = _parse_decimal(datos.get("saldo_inicial"), "saldo_inicial", contexto)
        fecha_contable_raw = datos.get("fecha_contable")
        fecha_contable = _parse_fecha(fecha_contable_raw, "fecha_contable", contexto) if fecha_contable_raw is not None else None
        normalizados = {
            "cuenta_id": cuenta_id,
            "nombre": nombre,
            "tipo": tipo_cuenta,
            "moneda": moneda,
            "saldo_inicial": saldo_inicial,
            "fecha_contable": fecha_contable,
        }
        clave = (tipo, id_uuid, cuenta_id, nombre, tipo_cuenta, moneda, saldo_inicial, fecha_contable, ts_utc, dispositivo)

    elif tipo == "MovimientoRegistrado":
        cuenta_id = _parse_uuid(datos.get("cuenta_id"), "cuenta_id", contexto)
        tipo_mov = _parse_str(datos, "tipo", contexto)
        if tipo_mov not in TIPOS_MOVIMIENTO_VALIDOS:
            raise AuditoriaError(f"{contexto}: tipo de movimiento inválido '{tipo_mov}'.")
        cantidad, moneda = _parse_monto(datos, "monto", contexto)
        categoria_id = _parse_str(datos, "categoria_id", contexto)
        descripcion = _parse_str(datos, "descripcion", contexto)
        fecha = _parse_fecha(datos.get("fecha"), "fecha", contexto)
        normalizados = {
            "cuenta_id": cuenta_id,
            "tipo": tipo_mov,
            "cantidad": cantidad,
            "moneda": moneda,
            "categoria_id": categoria_id,
            "descripcion": descripcion,
            "fecha": fecha,
        }
        clave = (
            tipo, id_uuid, cuenta_id, tipo_mov, cantidad, moneda,
            categoria_id, descripcion, fecha, ts_utc, dispositivo,
        )

    elif tipo == "MovimientoCorregido":
        cuenta_id = _parse_uuid(datos.get("cuenta_id"), "cuenta_id", contexto)
        orig_id = _parse_uuid(datos.get("movimiento_original_id"), "movimiento_original_id", contexto)
        ajuste_cant, ajuste_mon = _parse_monto(datos, "monto_ajuste", contexto)
        vig_cant, vig_mon = _parse_monto(datos, "nuevo_monto_vigente", contexto)
        nueva_cat = _parse_str_opcional(datos, "nueva_categoria_id", contexto)
        nueva_desc = _parse_str_opcional(datos, "nueva_descripcion", contexto)
        nueva_fecha_raw = datos.get("nueva_fecha")
        nueva_fecha = _parse_fecha(nueva_fecha_raw, "nueva_fecha", contexto) if nueva_fecha_raw is not None else None
        normalizados = {
            "cuenta_id": cuenta_id,
            "movimiento_original_id": orig_id,
            "monto_ajuste_cantidad": ajuste_cant,
            "monto_ajuste_moneda": ajuste_mon,
            "nuevo_monto_cantidad": vig_cant,
            "nuevo_monto_moneda": vig_mon,
            "nueva_categoria_id": nueva_cat,
            "nueva_descripcion": nueva_desc,
            "nueva_fecha": nueva_fecha,
        }
        clave = (
            tipo, id_uuid, cuenta_id, orig_id, ajuste_cant, ajuste_mon,
            vig_cant, vig_mon, nueva_cat, nueva_desc, nueva_fecha, ts_utc, dispositivo,
        )

    elif tipo == "GastoDeGrupoAplicado":
        evento_srv = _parse_str(datos, "evento_servidor_id", contexto)
        grupo_id = _parse_str(datos, "grupo_id", contexto)
        gasto_id = _parse_str(datos, "gasto_id", contexto)
        cuenta_id = _parse_uuid(datos.get("cuenta_id"), "cuenta_id", contexto)
        cantidad, moneda = _parse_monto(datos, "monto", contexto)
        descripcion = _parse_str(datos, "descripcion", contexto)
        fecha = _parse_fecha(datos.get("fecha"), "fecha", contexto)
        incluye_redondeo = _parse_bool(datos, "incluye_redondeo", contexto)
        categoria_id = _parse_str_opcional(datos, "categoria_id", contexto)
        normalizados = {
            "evento_servidor_id": evento_srv,
            "grupo_id": grupo_id,
            "gasto_id": gasto_id,
            "cuenta_id": cuenta_id,
            "cantidad": cantidad,
            "moneda": moneda,
            "categoria_id": categoria_id,
            "descripcion": descripcion,
            "fecha": fecha,
            "incluye_redondeo": incluye_redondeo,
        }
        clave = (
            tipo, id_uuid, evento_srv, grupo_id, gasto_id, cuenta_id,
            cantidad, moneda, categoria_id, descripcion, fecha, incluye_redondeo, ts_utc, dispositivo,
        )

    elif tipo == "MonedaCreada":
        codigo = _parse_str(datos, "codigo", contexto)
        nombre = _parse_str(datos, "nombre", contexto)
        simbolo = _parse_str(datos, "simbolo", contexto)
        decimales = _parse_int(datos, "decimales", contexto)
        if not (0 <= decimales <= 8):
            raise AuditoriaError(f"{contexto}: 'decimales' debe estar entre 0 y 8.")
        normalizados = {
            "codigo": codigo,
            "nombre": nombre,
            "simbolo": simbolo,
            "decimales": decimales,
        }
        clave = (tipo, id_uuid, codigo, nombre, simbolo, decimales, ts_utc, dispositivo)

    elif tipo == "MonedaBaseCambiada":
        nueva_base = _parse_str(datos, "nueva_moneda_base", contexto)
        normalizados = {"nueva_moneda_base": nueva_base}
        clave = (tipo, id_uuid, nueva_base, ts_utc, dispositivo)

    elif tipo == "TasaRegistrada":
        mon_orig = _parse_str(datos, "moneda_origen", contexto)
        mon_dest = _parse_str(datos, "moneda_destino", contexto)
        valor = _parse_decimal(datos.get("valor"), "valor", contexto)
        fecha = _parse_fecha(datos.get("fecha"), "fecha", contexto)
        fuente = _parse_str(datos, "fuente", contexto)
        normalizados = {
            "moneda_origen": mon_orig,
            "moneda_destino": mon_dest,
            "valor": valor,
            "fecha": fecha,
            "fuente": fuente,
        }
        clave = (tipo, id_uuid, mon_orig, mon_dest, valor, fecha, fuente, ts_utc, dispositivo)

    elif tipo == "TasaEliminada":
        tasa_id = _parse_uuid(datos.get("tasa_id"), "tasa_id", contexto)
        normalizados = {"tasa_id": tasa_id}
        clave = (tipo, id_uuid, tasa_id, ts_utc, dispositivo)

    elif tipo == "CategoriaCreada":
        nombre = _parse_str(datos, "nombre", contexto)
        tipo_cat = datos.get("tipo", "gasto")
        if not isinstance(tipo_cat, str) or tipo_cat not in TIPOS_CATEGORIA_VALIDOS:
            raise AuditoriaError(f"{contexto}: tipo de categoría inválido '{tipo_cat}'.")
        padre_id = _parse_str_opcional(datos, "padre_id", contexto)
        normalizados = {"nombre": nombre, "tipo": tipo_cat, "padre_id": padre_id}
        clave = (tipo, id_uuid, nombre, tipo_cat, padre_id, ts_utc, dispositivo)

    elif tipo == "CategoriaRenombrada":
        categoria_id = _parse_str(datos, "categoria_id", contexto)
        nuevo_nombre = _parse_str(datos, "nuevo_nombre", contexto)
        normalizados = {"categoria_id": categoria_id, "nuevo_nombre": nuevo_nombre}
        clave = (tipo, id_uuid, categoria_id, nuevo_nombre, ts_utc, dispositivo)

    elif tipo == "CategoriaArchivada":
        categoria_id = _parse_str(datos, "categoria_id", contexto)
        normalizados = {"categoria_id": categoria_id}
        clave = (tipo, id_uuid, categoria_id, ts_utc, dispositivo)

    elif tipo == "CategoriaEliminada":
        categoria_id = _parse_str(datos, "categoria_id", contexto)
        normalizados = {"categoria_id": categoria_id}
        clave = (tipo, id_uuid, categoria_id, ts_utc, dispositivo)

    elif tipo == "PresupuestoDefinido":
        categoria_id = _parse_str(datos, "categoria_id", contexto)
        monto_limite = _parse_decimal(datos.get("monto_limite"), "monto_limite", contexto)
        moneda = _parse_str(datos, "moneda", contexto)
        umbral = _parse_int(datos, "umbral_porcentaje", contexto)
        anio_mes = _parse_str(datos, "anio_mes", contexto)
        normalizados = {
            "categoria_id": categoria_id,
            "monto_limite": monto_limite,
            "moneda": moneda,
            "umbral_porcentaje": umbral,
            "anio_mes": anio_mes,
        }
        clave = (tipo, id_uuid, categoria_id, monto_limite, moneda, umbral, anio_mes, ts_utc, dispositivo)

    elif tipo == "PresupuestoQuitado":
        categoria_id = _parse_str(datos, "categoria_id", contexto)
        anio_mes = _parse_str(datos, "anio_mes", contexto)
        normalizados = {"categoria_id": categoria_id, "anio_mes": anio_mes}
        clave = (tipo, id_uuid, categoria_id, anio_mes, ts_utc, dispositivo)

    else:
        raise AuditoriaError(f"{contexto}: variante de evento desconocida '{tipo}'.")

    return EventoNormalizado(
        tipo_evento=tipo,
        id_uuid=id_uuid,
        timestamp_utc=ts_utc,
        dispositivo_origen=dispositivo,
        datos=normalizados,
        clave_igualdad=clave,
    )


def cargar_y_validar_exportacion(ruta: Path) -> tuple[str, int, list[EventoNormalizado]]:
    if not ruta.exists():
        raise AuditoriaError(f"El archivo no existe: {ruta}")
    if not ruta.is_file():
        raise AuditoriaError(f"La ruta no corresponde a un archivo regular: {ruta}")

    try:
        raw_bytes = ruta.read_bytes()
    except OSError as exc:
        raise AuditoriaError(f"No se pudo leer el archivo '{ruta}': {exc}") from exc

    if len(raw_bytes) == 0:
        raise AuditoriaError("El archivo de respaldo está vacío.")

    if raw_bytes.startswith(MAGIC_CIFRADO):
        raise AuditoriaError(
            "El archivo está cifrado (cabecera CCBK). Debe exportarse sin cifrado o descifrarse antes de auditar."
        )

    try:
        texto = raw_bytes.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise AuditoriaError("El archivo no es UTF-8 válido o está corrupto.") from exc

    texto = texto.replace("\r\n", "\n")
    if texto.endswith("\n"):
        texto = texto[:-1]

    lineas = texto.split("\n")
    partes_cabecera = lineas[0].split("|")
    if len(partes_cabecera) != 3:
        raise AuditoriaError(
            f"Cabecera inválida: se esperaba '{FORMATO_ESPERADO}|<iso8601>|<cantidad>'."
        )

    version, fecha_exp_str, cantidad_str = partes_cabecera
    if version.startswith("CC_EXPORT_V") and version != FORMATO_ESPERADO:
        raise AuditoriaError(f"Versión de formato de respaldo no soportada: {version}")
    if version != FORMATO_ESPERADO:
        raise AuditoriaError(f"Cabecera inválida: versión inesperada '{version}'.")

    _parse_iso_utc(fecha_exp_str, "fecha_exportacion", "Cabecera")

    if not cantidad_str.isdigit():
        raise AuditoriaError(f"Cabecera inválida: cantidad de eventos no numérica '{cantidad_str}'.")
    cantidad_esperada = int(cantidad_str)

    lineas_eventos = lineas[1:]
    eventos_parseados: list[EventoNormalizado] = []
    for idx, linea in enumerate(lineas_eventos, start=2):
        eventos_parseados.append(_validar_y_normalizar_evento(linea, idx))

    if len(eventos_parseados) != cantidad_esperada:
        raise AuditoriaError(
            f"Cantidad de eventos no coincide con la cabecera: esperados {cantidad_esperada}, encontrados {len(eventos_parseados)}."
        )

    vistos: dict[UUID, EventoNormalizado] = {}
    unicos: list[EventoNormalizado] = []
    for ev in eventos_parseados:
        previo = vistos.get(ev.id_uuid)
        if previo is not None:
            if previo.clave_igualdad != ev.clave_igualdad:
                raise AuditoriaError(
                    f"Colisión de ID detectada para {ev.id_uuid}: mismo identificador con datos distintos."
                )
            continue
        vistos[ev.id_uuid] = ev
        unicos.append(ev)

    unicos.sort(key=lambda e: (e.timestamp_utc, e.dispositivo_origen, e.id_uuid))
    return version, cantidad_esperada, unicos


def _construir_catalogo_y_moneda_base(
    eventos: list[EventoNormalizado],
) -> tuple[dict[str, dict[str, Any]], str]:
    catalogo = {k: dict(v) for k, v in CATALOGO_BASE.items()}
    monedas_personalizadas: set[str] = set()
    moneda_base = "USD"

    for ev in eventos:
        if ev.tipo_evento == "MonedaCreada":
            codigo = ev.datos["codigo"].strip().upper()
            if codigo in CATALOGO_BASE:
                raise AuditoriaError(f"Código de moneda repetido en el libro: '{codigo}'.")
            if codigo not in monedas_personalizadas:
                monedas_personalizadas.add(codigo)
                catalogo[codigo] = {
                    "codigo": codigo,
                    "nombre": ev.datos["nombre"],
                    "simbolo": ev.datos["simbolo"],
                    "decimales": ev.datos["decimales"],
                }
        elif ev.tipo_evento == "MonedaBaseCambiada":
            moneda_base = ev.datos["nueva_moneda_base"].strip()

    if moneda_base not in catalogo:
        raise AuditoriaError(f"La moneda base '{moneda_base}' no pertenece al catálogo.")

    return catalogo, moneda_base


def _tasa_vigente(
    tasas_ordenadas: list[EventoNormalizado],
    origen: str,
    destino: str,
    fecha_corte: date,
) -> tuple[EventoNormalizado, bool] | None:
    for inversa in (False, True):
        for t in tasas_ordenadas:
            if t.datos["fecha"] <= fecha_corte and t.datos["valor"] > Decimal(0):
                if inversa:
                    if t.datos["moneda_origen"] == destino and t.datos["moneda_destino"] == origen:
                        return t, True
                else:
                    if t.datos["moneda_origen"] == origen and t.datos["moneda_destino"] == destino:
                        return t, False
    return None


def reconstruir_patrimonio(
    version: str,
    cantidad_eventos: int,
    eventos: list[EventoNormalizado],
    fecha_corte: date,
) -> dict[str, Any]:
    catalogo, moneda_base = _construir_catalogo_y_moneda_base(eventos)

    cuentas: dict[UUID, dict[str, Any]] = {}
    movimientos: dict[UUID, dict[str, Any]] = {}
    tasas_eliminadas: set[UUID] = set()
    tasas_registradas: list[EventoNormalizado] = []

    for ev in eventos:
        if ev.tipo_evento == "CuentaCreada":
            fecha_alta = ev.datos["fecha_contable"] if ev.datos.get("fecha_contable") is not None else ev.timestamp_utc.date()
            if fecha_alta <= fecha_corte:
                cuenta_id = ev.datos["cuenta_id"]
                if cuenta_id in cuentas:
                    raise AuditoriaError("Cuenta creada más de una vez.")
                nombre = ev.datos["nombre"].strip()
                if not nombre:
                    raise AuditoriaError("Cuenta con nombre vacío.")
                moneda = ev.datos["moneda"]
                if moneda not in catalogo:
                    raise AuditoriaError(f"Moneda '{moneda}' fuera del catálogo.")
                saldo_inicial = ev.datos["saldo_inicial"]
                if saldo_inicial < Decimal(0):
                    raise AuditoriaError("El saldo inicial de la cuenta no puede ser negativo.")
                if _escala_decimal(saldo_inicial) > catalogo[moneda]["decimales"]:
                    raise AuditoriaError(
                        f"El saldo inicial excede los decimales permitidos para {moneda}."
                    )
                cuentas[cuenta_id] = {
                    "cuenta_id": cuenta_id,
                    "nombre": nombre,
                    "moneda": moneda,
                    "saldo": saldo_inicial,
                }

        elif ev.tipo_evento == "MovimientoRegistrado":
            movimientos[ev.id_uuid] = {
                "cuenta_id": ev.datos["cuenta_id"],
                "tipo": ev.datos["tipo"],
                "cantidad": ev.datos["cantidad"],
                "moneda": ev.datos["moneda"],
                "fecha": ev.datos["fecha"],
            }

        elif ev.tipo_evento == "GastoDeGrupoAplicado":
            movimientos[ev.id_uuid] = {
                "cuenta_id": ev.datos["cuenta_id"],
                "tipo": "Gasto",
                "cantidad": ev.datos["cantidad"],
                "moneda": ev.datos["moneda"],
                "fecha": ev.datos["fecha"],
            }

        elif ev.tipo_evento == "MovimientoCorregido":
            orig_id = ev.datos["movimiento_original_id"]
            mov = movimientos.get(orig_id)
            if mov is None:
                raise AuditoriaError("Corrección sin movimiento original.")

            if (
                mov["cuenta_id"] != ev.datos["cuenta_id"]
                or mov["moneda"] != ev.datos["nuevo_monto_moneda"]
                or mov["moneda"] != ev.datos["monto_ajuste_moneda"]
            ):
                raise AuditoriaError("La corrección no coincide con la cuenta o moneda original.")

            with localcontext(CONTEXTO_DECIMAL):
                diferencia = ev.datos["nuevo_monto_cantidad"] - mov["cantidad"]
                esperado = diferencia if mov["tipo"] == "Ingreso" else -diferencia
            if esperado != ev.datos["monto_ajuste_cantidad"]:
                raise AuditoriaError("Delta de corrección inconsistente.")

            mov["cantidad"] = ev.datos["nuevo_monto_cantidad"]
            if ev.datos["nueva_fecha"] is not None:
                mov["fecha"] = ev.datos["nueva_fecha"]

        elif ev.tipo_evento == "TasaEliminada":
            tasas_eliminadas.add(ev.datos["tasa_id"])

        elif ev.tipo_evento == "TasaRegistrada":
            tasas_registradas.append(ev)

    with localcontext(CONTEXTO_DECIMAL):
        for mov in movimientos.values():
            if mov["fecha"] > fecha_corte:
                continue
            cuenta = cuentas.get(mov["cuenta_id"])
            if cuenta is None:
                continue
            if cuenta["moneda"] != mov["moneda"]:
                raise AuditoriaError("Moneda del movimiento incompatible con la cuenta.")
            max_dec = catalogo[cuenta["moneda"]]["decimales"]
            if _escala_decimal(mov["cantidad"]) > max_dec:
                raise AuditoriaError(
                    f"El monto vigente excede los decimales permitidos para {cuenta['moneda']}."
                )
            if mov["cantidad"] < Decimal(0):
                raise AuditoriaError("El monto vigente no puede ser negativo.")

            delta = mov["cantidad"] if mov["tipo"] == "Ingreso" else -mov["cantidad"]
            cuenta["saldo"] += delta

    cuentas_ordenadas = sorted(
        cuentas.values(),
        key=lambda c: (c["nombre"].lower(), str(c["cuenta_id"])),
    )

    totales_por_moneda: dict[str, Decimal] = {}
    with localcontext(CONTEXTO_DECIMAL):
        for cuenta in cuentas_ordenadas:
            moneda = cuenta["moneda"]
            totales_por_moneda[moneda] = totales_por_moneda.get(moneda, Decimal(0)) + cuenta["saldo"]

    tasas_activas = [t for t in tasas_registradas if t.id_uuid not in tasas_eliminadas]
    tasas_activas.sort(
        key=lambda t: (t.datos["fecha"], t.timestamp_utc, t.id_uuid),
        reverse=True,
    )

    acumulado = Decimal(0)
    tasas_faltantes: list[dict[str, str]] = []
    subtotales_json: list[dict[str, str]] = []

    with localcontext(CONTEXTO_DECIMAL):
        for moneda in sorted(totales_por_moneda.keys()):
            total = totales_por_moneda[moneda]
            decimales_mon = catalogo[moneda]["decimales"]
            subtotales_json.append(
                {
                    "moneda": moneda,
                    "total": _formatear_monto(total, decimales_mon),
                }
            )

            if moneda == moneda_base:
                convertido = total
            else:
                res = _tasa_vigente(tasas_activas, moneda, moneda_base, fecha_corte)
                if res is None:
                    tasas_faltantes.append(
                        {"moneda_origen": moneda, "moneda_destino": moneda_base}
                    )
                    continue
                tasa, inversa = res
                convertido = (total / tasa.datos["valor"]) if inversa else (total * tasa.datos["valor"])

            acumulado += convertido

    if tasas_faltantes:
        total_consolidado: str | None = None
    else:
        total_consolidado = _formatear_monto(acumulado, catalogo[moneda_base]["decimales"])

    cuentas_json = [
        {
            "cuenta_id": str(c["cuenta_id"]),
            "nombre": c["nombre"],
            "moneda": c["moneda"],
            "saldo": _formatear_monto(c["saldo"], catalogo[c["moneda"]]["decimales"]),
        }
        for c in cuentas_ordenadas
    ]

    return {
        "formato_version": version,
        "cantidad_eventos": cantidad_eventos,
        "fecha_corte": fecha_corte.isoformat(),
        "moneda_base": moneda_base,
        "cuentas": cuentas_json,
        "subtotales": subtotales_json,
        "total_consolidado": total_consolidado,
        "tasas_faltantes": tasas_faltantes,
    }


def _imprimir_reporte_legible(resultado: dict[str, Any]) -> None:
    print(f"Auditoría de Respaldo ({resultado['formato_version']})")
    print(f"Eventos en cabecera : {resultado['cantidad_eventos']}")
    print(f"Fecha de corte      : {resultado['fecha_corte']}")
    print(f"Moneda base         : {resultado['moneda_base']}")
    print()
    print("Cuentas:")
    if not resultado["cuentas"]:
        print("  (sin cuentas registradas a la fecha de corte)")
    for c in resultado["cuentas"]:
        print(f"  - {c['nombre']} [{c['cuenta_id']}] ({c['moneda']}): {c['saldo']}")
    print()
    print("Subtotales por moneda:")
    if not resultado["subtotales"]:
        print("  (sin subtotales)")
    for s in resultado["subtotales"]:
        print(f"  - {s['moneda']}: {s['total']}")
    print()
    if resultado["total_consolidado"] is not None:
        print(f"Total consolidado ({resultado['moneda_base']}): {resultado['total_consolidado']}")
    else:
        print(f"Total consolidado ({resultado['moneda_base']}): NO DISPONIBLE (tasas faltantes)")
        for tf in resultado["tasas_faltantes"]:
            print(f"  * Falta tasa {tf['moneda_origen']} -> {tf['moneda_destino']}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Auditoría externa e independiente de respaldos CC_EXPORT_V1."
    )
    parser.add_argument("ruta_archivo", help="Ruta al archivo NDJSON exportado.")
    parser.add_argument(
        "--fecha",
        dest="fecha",
        default=None,
        help="Fecha de corte económica YYYY-MM-DD (por defecto hoy UTC).",
    )
    parser.add_argument(
        "--json",
        action="store_true",
        help="Emite el resultado estructurado en JSON exacto por stdout.",
    )

    try:
        args = parser.parse_args(argv)
    except SystemExit as exc:
        return 1 if exc.code != 0 else 0

    try:
        if args.fecha is not None:
            fecha_corte = _parse_fecha(args.fecha, "--fecha", "Argumentos")
        else:
            fecha_corte = datetime.now(timezone.utc).date()

        version, cantidad_eventos, eventos = cargar_y_validar_exportacion(Path(args.ruta_archivo))
        resultado = reconstruir_patrimonio(version, cantidad_eventos, eventos, fecha_corte)
    except AuditoriaError as exc:
        print(f"Error de auditoría: {exc}", file=sys.stderr)
        return 1

    if args.json:
        print(json.dumps(resultado, ensure_ascii=False, indent=2))
    else:
        _imprimir_reporte_legible(resultado)
    return 0


if __name__ == "__main__":
    sys.exit(main())
