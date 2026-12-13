"""Valida OpenAPI y contrasta su contrato con el código del servidor.

--solo-contrato permite ejecutar las comprobaciones propias sin el validador
OpenAPI externo. CI ejecuta ambas comprobaciones sin esa opción.
"""
import argparse
import re
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]
DTO_SCHEMAS = {
    'RegistroRequestDto': 'RegistroRequest', 'LoginRequestDto': 'LoginRequest',
    'UsuarioRespuestaDto': 'Usuario', 'LoginRespuestaDto': 'Sesion',
    'ErrorRespuestaDto': 'Error', 'UsuarioPerfilPublicoDto': 'UsuarioPerfilPublico',
    'InvitarAmigoRequestDto': 'CrearAmistadRequest',
    'RespuestaAmistadRequestDto': 'RespuestaSolicitudRequest',
    'AmistadResponseDto': 'AmistadResponse', 'AmigoItemDto': 'AmigoItem',
    'InvitacionAmistadItemDto': 'InvitacionAmistadItem',
    'ListadoAmistadesResponseDto': 'ListadoAmistadesResponse',
    'CrearGrupoRequestDto': 'CrearGrupoRequest', 'GrupoResponseDto': 'GrupoResponse',
    'InvitarMiembroGrupoRequestDto': 'InvitarMiembroRequest',
    'RespuestaInvitacionGrupoRequestDto': 'RespuestaSolicitudRequest',
    'MiembroGrupoResponseDto': 'MiembroGrupoResponse',
    'InvitacionGrupoItemDto': 'InvitacionGrupoItem',
    'ListadoMisGruposResponseDto': 'ListadoMisGruposResponse',
    'RegistrarGastoRequestDto': 'RegistrarGastoRequest',
    'GastoDivisionItemDto': 'GastoDivisionItem', 'GastoResponseDto': 'GastoResponse',
    'BalanceMiembroDto': 'BalanceMiembro', 'GrupoDetalleResponseDto': 'GrupoDetalleResponse',
    'CambioEventoDto': 'CambioEvento', 'CambiosResponseDto': 'CambiosResponse',
    'ParticipanteGastoInput': 'ParticipanteInput',
}


def rutas_rust():
    resultado = set()
    archivos = [ROOT / 'server_cc/src/lib.rs'] + list((ROOT / 'server_cc/src/handlers').glob('*.rs'))
    for archivo in archivos:
        texto = archivo.read_text(encoding='utf-8-sig')
        for match in re.finditer(r'\.route\(\s*"([^"]+)"\s*,', texto):
            inicio = match.end()
            profundidad = 1
            posicion = inicio
            while profundidad and posicion < len(texto):
                if texto[posicion] == '(':
                    profundidad += 1
                elif texto[posicion] == ')':
                    profundidad -= 1
                posicion += 1
            expresion = texto[inicio:posicion - 1]
            for metodo in re.findall(r'\b(get|post|put|patch|delete|head|options)\s*\(', expresion):
                resultado.add((match[1], metodo))
    return resultado


def validar_contrato(documento):
    schemas = documento['components']['schemas']
    fuentes = '\n'.join((ROOT / ('server_cc/src/' + nombre)).read_text(encoding='utf-8-sig')
                         for nombre in ['dtos.rs', 'division.rs'])
    for dto, schema in DTO_SCHEMAS.items():
        match = re.search(r'pub struct ' + dto + r'\s*\{(.*?)\n\}', fuentes, re.S)
        assert match, f'DTO no encontrado: {dto}'
        campos = dict(re.findall(r'pub\s+(\w+)\s*:\s*([^\n]+)', match[1]))
        propiedades = set(schemas[schema]['properties'])
        assert propiedades == set(campos), f'{dto}: campos distintos: {propiedades ^ set(campos)}'
        requeridos = set(schemas[schema].get('required', []))
        assert requeridos <= propiedades, f'{schema}: required contiene campos inexistentes'
        for campo, tipo in campos.items():
            propiedad = schemas[schema]['properties'][campo]
            if tipo.strip().startswith('bool'):
                assert propiedad.get('type') == 'boolean', f'{dto}.{campo}: debe ser boolean'
            if 'Option<' not in tipo and campo != 'username':
                assert campo in requeridos, f'{dto}.{campo}: falta en required'
    version = re.search(r'^version\s*=\s*"([^"]+)"',
                        (ROOT / 'server_cc/Cargo.toml').read_text(), re.M)[1]
    assert documento['info']['version'] == version, 'Versiones OpenAPI/Cargo diferentes'
    assert 'env!("CARGO_PKG_VERSION")' in (ROOT / 'server_cc/src/lib.rs').read_text(), 'Ping no usa versión Cargo'
    metodos = {'get', 'post', 'put', 'patch', 'delete', 'head', 'options'}
    rutas = {(ruta, metodo) for ruta, item in documento['paths'].items()
             for metodo in item if metodo in metodos}
    assert rutas == rutas_rust(), f'Rutas distintas: {rutas ^ rutas_rust()}'
    errores = (ROOT / 'server_cc/src/errores.rs').read_text()
    codigos = set(re.findall(r'"([A-Z][A-Z_]+)"', errores)) | {'ERROR_CALCULO', 'JSON_INVALIDO'}
    assert codigos == set(schemas['Error']['properties']['codigo']['enum']), 'Códigos de error desalineados'
    def recorrer(valor):
        if isinstance(valor, dict):
            if '$ref' in valor:
                ref = valor['$ref']
                assert ref.startswith('#/'), f'Referencia externa inesperada: {ref}'
                destino = documento
                for parte in ref[2:].split('/'):
                    destino = destino[parte.replace('~1', '/').replace('~0', '~')]
            for hijo in valor.values():
                recorrer(hijo)
        elif isinstance(valor, list):
            for hijo in valor:
                recorrer(hijo)
    recorrer(documento)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--solo-contrato', action='store_true')
    args = parser.parse_args()
    documento = yaml.safe_load((ROOT / 'docs/openapi.yaml').read_text(encoding='utf-8-sig'))
    if not args.solo_contrato:
        from openapi_spec_validator import validate_spec
        validate_spec(documento)
    validar_contrato(documento)
    print('Contrato HTTP alineado: DTOs, rutas, referencias, versión y códigos de error.')
    if args.solo_contrato:
        print('Pendiente en esta ejecución: validación completa de la especificación OpenAPI.')


if __name__ == '__main__':
    main()
