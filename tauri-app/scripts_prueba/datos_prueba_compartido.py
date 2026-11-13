#!/usr/bin/env python3
"""
datos_prueba_compartido.py — Carga datos de prueba de la Entrega 6 en el servidor central (server_cc),
usando su API igual que lo haría la app: usuarios, amistades, grupos y gastos compartidos.
Solo para desarrollo local. Ningún dato del libro personal (cuentas, movimientos, tasas) viaja al servidor.

Uso:
  1. Levanta el servidor:          cd server_cc && cargo run
  2. En otra terminal, desde la raíz del repositorio:
                                   python3 tauri-app/scripts/datos_prueba_compartido.py
     Si el servidor está en otra dirección:
                                   SERVER_URL=http://127.0.0.1:3000 python3 tauri-app/scripts/datos_prueba_compartido.py

Se puede correr varias veces: lo que ya existe no se duplica.

Qué deja cargado (igual que el flujo "The Split Flow" de la Entrega 6):
  - Usuarios ana, beto, carla, diego y lia (contraseña de todos: clave-prueba-2026).
  - ana es amiga de beto y de carla. diego le envió una invitación a ana (pendiente) y ana le envió una a lia (pendiente).
  - Grupo "Viaje a Mérida" (USD, administra ana) con ana, beto y carla, y dos gastos:
      * ana pagó 100,00 en partes iguales  -> 33,34 · 33,33 · 33,33 (ana lleva el centavo de redondeo)
      * beto pagó 60,00 por porcentajes 50/25/25
    Balances esperados: ana +36,66 · beto +11,67 · carla −48,33 (suman 0,00).
  - Grupo "Escapada a Choroní" (USD, administra ana) con una invitación pendiente para carla.
  - diego no es miembro de ningún grupo (sirve para probar el aislamiento).
"""

import json
import os
import sys
import urllib.error
import urllib.request

SERVIDOR = os.environ.get("SERVER_URL", "http://127.0.0.1:3000").rstrip("/")
CONTRASENA = "clave-prueba-2026"

USUARIOS = [
    ("ana", "Ana Rodríguez"),
    ("beto", "Beto Martínez"),
    ("carla", "Carla Pérez"),
    ("diego", "Diego Suárez"),
    ("lia", "Lía Fernández"),
]


class ErrorServidor(Exception):
    pass


def llamar(metodo, ruta, token=None, cuerpo=None, aceptar=()):
    """Hace una petición al servidor. Devuelve (estado HTTP, respuesta JSON o None).
    Los estados de `aceptar` (ej. 409 "ya existe") no se tratan como error."""
    datos = json.dumps(cuerpo).encode("utf-8") if cuerpo is not None else None
    peticion = urllib.request.Request(SERVIDOR + ruta, data=datos, method=metodo)
    peticion.add_header("Content-Type", "application/json")
    if token:
        peticion.add_header("Authorization", f"Bearer {token}")
    try:
        with urllib.request.urlopen(peticion, timeout=10) as respuesta:
            texto = respuesta.read().decode("utf-8")
            return respuesta.status, (json.loads(texto) if texto else None)
    except urllib.error.HTTPError as error:
        texto = error.read().decode("utf-8")
        contenido = json.loads(texto) if texto.startswith("{") else texto
        if error.code in aceptar:
            return error.code, contenido
        raise ErrorServidor(f"{metodo} {ruta} respondió {error.code}: {contenido}") from None
    except urllib.error.URLError as error:
        raise ErrorServidor(
            f"No se pudo conectar con {SERVIDOR} ({error.reason}). ¿Está corriendo `cargo run` en server_cc?"
        ) from None


def preparar_usuarios():
    """Registra a cada usuario (si ya existe, sigue) e inicia sesión. Devuelve {usuario: {"id", "token"}}."""
    sesiones = {}
    for usuario, nombre in USUARIOS:
        estado, _ = llamar(
            "POST",
            "/usuarios",
            cuerpo={
                "nombre_de_usuario": usuario,
                "nombre_visible": nombre,
                "correo": f"{usuario}@prueba.test",
                "contrasena": CONTRASENA,
            },
            aceptar=(409,),
        )
        _, sesion = llamar("POST", "/sesiones", cuerpo={"correo": f"{usuario}@prueba.test", "contrasena": CONTRASENA})
        sesiones[usuario] = {"id": sesion["usuario"]["id"], "token": sesion["token"]}
        print(f"  {'creado ' if estado == 201 else 'ya existía'}  @{usuario}")
    return sesiones


def amistad(sesiones, emisor, receptor, aceptar):
    """emisor invita a receptor; si `aceptar`, el receptor acepta. No repite lo que ya existe."""
    id_receptor = sesiones[receptor]["id"]
    _, listado = llamar("GET", "/amistades", token=sesiones[emisor]["token"])
    ya_amigos = any(a["usuario_id"] == id_receptor for a in listado["amigos"])
    if ya_amigos:
        print(f"  @{emisor} y @{receptor} ya son amigos")
        return

    llamar("POST", "/amistades", token=sesiones[emisor]["token"], cuerpo={"usuario_id": id_receptor}, aceptar=(409,))
    if not aceptar:
        print(f"  @{emisor} invitó a @{receptor} (queda pendiente)")
        return

    _, recibidas = llamar("GET", "/amistades", token=sesiones[receptor]["token"])
    for invitacion in recibidas["invitaciones_recibidas"]:
        if invitacion["usuario_id"] == sesiones[emisor]["id"]:
            llamar(
                "POST",
                f"/amistades/{invitacion['amistad_id']}/respuesta",
                token=sesiones[receptor]["token"],
                cuerpo={"aceptar": True},
            )
    print(f"  @{emisor} y @{receptor} ahora son amigos")


def grupo(sesiones, admin, nombre, actividad, descripcion, miembros_que_aceptan, invitados_pendientes):
    """Crea el grupo si no existe, invita y hace aceptar a quien corresponda. Devuelve el id del grupo."""
    token_admin = sesiones[admin]["token"]
    _, listado = llamar("GET", "/grupos", token=token_admin)
    existente = next((g for g in listado["grupos"] if g["nombre"] == nombre), None)
    if existente:
        id_grupo = existente["id"]
        print(f"  el grupo «{nombre}» ya existía")
    else:
        _, creado = llamar(
            "POST",
            "/grupos",
            token=token_admin,
            cuerpo={"nombre": nombre, "descripcion": descripcion, "moneda": "USD", "actividad": actividad},
        )
        id_grupo = creado["id"]
        print(f"  grupo «{nombre}» creado")

    for usuario in miembros_que_aceptan + invitados_pendientes:
        llamar(
            "POST",
            f"/grupos/{id_grupo}/miembros",
            token=token_admin,
            cuerpo={"usuario_id": sesiones[usuario]["id"]},
            aceptar=(409,),
        )
    for usuario in miembros_que_aceptan:
        # Si ya era miembro, el servidor responde 404 o 409: no pasa nada
        llamar(
            "POST",
            f"/grupos/{id_grupo}/miembros/yo/respuesta",
            token=sesiones[usuario]["token"],
            cuerpo={"aceptar": True},
            aceptar=(404, 409),
        )
    if miembros_que_aceptan:
        print(f"    miembros: @{admin}, " + ", ".join(f"@{u}" for u in miembros_que_aceptan))
    if invitados_pendientes:
        print("    invitación pendiente para: " + ", ".join(f"@{u}" for u in invitados_pendientes))
    return id_grupo


def gastos_del_viaje(sesiones, id_grupo):
    """Los dos gastos del ejemplo de la Entrega 6, solo si el grupo todavía no tiene gastos."""
    _, detalle = llamar("GET", f"/grupos/{id_grupo}", token=sesiones["ana"]["token"])
    if detalle["gastos"]:
        print("  el grupo ya tenía gastos; no se agregan otros")
    else:
        ids = {u: sesiones[u]["id"] for u in ("ana", "beto", "carla")}
        llamar(
            "POST",
            f"/grupos/{id_grupo}/gastos",
            token=sesiones["ana"]["token"],
            cuerpo={
                "concepto": "Alojamiento en la posada",
                "monto": "100.00",
                "fecha": "2026-11-10",
                "pagado_por": ids["ana"],
                "regla": "PARTES_IGUALES",
                "participantes": [{"usuario_id": ids[u], "valor": None} for u in ("ana", "beto", "carla")],
            },
        )
        llamar(
            "POST",
            f"/grupos/{id_grupo}/gastos",
            token=sesiones["beto"]["token"],
            cuerpo={
                "concepto": "Cena de bienvenida",
                "monto": "60.00",
                "fecha": "2026-11-11",
                "pagado_por": ids["beto"],
                "regla": "PORCENTAJES",
                "participantes": [
                    {"usuario_id": ids["ana"], "valor": "50"},
                    {"usuario_id": ids["beto"], "valor": "25"},
                    {"usuario_id": ids["carla"], "valor": "25"},
                ],
            },
        )
        print("  gastos registrados: 100,00 en partes iguales (ana) y 60,00 por porcentajes 50/25/25 (beto)")

    _, detalle = llamar("GET", f"/grupos/{id_grupo}", token=sesiones["ana"]["token"])
    for balance in detalle["balances"]:
        print(f"    balance @{balance['username']}: {balance['balance']}")


def main():
    print(f"Servidor: {SERVIDOR}\n")
    try:
        print("Usuarios")
        sesiones = preparar_usuarios()

        print("\nAmistades")
        amistad(sesiones, "ana", "beto", aceptar=True)
        amistad(sesiones, "ana", "carla", aceptar=True)
        amistad(sesiones, "diego", "ana", aceptar=False)
        amistad(sesiones, "ana", "lia", aceptar=False)

        print("\nGrupos")
        id_viaje = grupo(
            sesiones,
            "ana",
            "Viaje a Mérida",
            "Viaje a Mérida, marzo",
            "Compartimos cada momento, también las cuentas.",
            miembros_que_aceptan=["beto", "carla"],
            invitados_pendientes=[],
        )
        grupo(
            sesiones,
            "ana",
            "Escapada a Choroní",
            "Fin de semana en la playa",
            "Planificando el próximo viaje.",
            miembros_que_aceptan=[],
            invitados_pendientes=["carla"],
        )

        print("\nGastos de «Viaje a Mérida»")
        gastos_del_viaje(sesiones, id_viaje)
    except ErrorServidor as error:
        print(f"\nError: {error}")
        sys.exit(1)

    print("\nListo. Entra en la app con cualquiera de estos correos y la contraseña", CONTRASENA)
    for usuario, nombre in USUARIOS:
        print(f"  {usuario}@prueba.test  ({nombre})")


if __name__ == "__main__":
    main()
