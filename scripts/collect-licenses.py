"""Collect exact Cargo.lock dependency notices for embedding in the executable."""
import json, os, pathlib, subprocess, concurrent.futures, hashlib

root=pathlib.Path(__file__).resolve().parent.parent
cargo=pathlib.Path(os.environ['USERPROFILE'])/'.cargo/bin/cargo.exe'
metadata=json.loads(subprocess.check_output([str(cargo),'metadata','--locked','--offline','--format-version','1','--filter-platform','x86_64-pc-windows-msvc'],cwd=root))
cache=root/'docs/licenses/upstream'
cache.mkdir(exist_ok=True)
def fetch_missing(package,base):
    existing=[p for p in cache.glob(package['name']+'-'+package['version']+'-*') if not p.name.endswith('.source.json')]
    if existing:
        for path in existing:
            if path.name.endswith('-SELECTED'):
                path.with_name(path.name+'.source.json').write_text(json.dumps({'url':'https://www.apache.org/licenses/LICENSE-2.0.txt','sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'declared_license':package['license'],'selected':'Apache-2.0','vcs_revision':json.loads((base/'.cargo_vcs_info.json').read_text())['git']['sha1']},indent=2),encoding='utf-8')
        return existing
    repo=package.get('repository') or 'https://github.com/etemesi254/zune-image'
    info=json.loads((base/'.cargo_vcs_info.json').read_text())
    rev=info['git']['sha1']
    parts=repo.removesuffix('/').removesuffix('.git').split('/')
    if 'github.com' in parts:
        pos=parts.index('github.com'); origin=f'https://raw.githubusercontent.com/{parts[pos+1]}/{parts[pos+2]}/{rev}/'
    elif 'codeberg.org' in parts:
        pos=parts.index('codeberg.org');origin=f'https://codeberg.org/{parts[pos+1]}/{parts[pos+2]}/raw/commit/{rev}/'
    else:raise RuntimeError(repo)
    candidates=['LICENSE-MIT','LICENSE-APACHE','LICENSE','LICENSE.txt','LICENSE_1_0.txt','COPYING']
    paths=['']
    if package['name'] in ('gl_generator','khronos_api'):paths+=['gl_generator/','khronos_api/']
    if package['name']=='profiling':paths+=['profiling/']
    found=[]
    def download(relative):
        url=origin+relative
        filename=cache/(package['name']+'-'+package['version']+'-'+relative.replace('/','_'))
        if filename.exists():return filename
        result=subprocess.run(['curl.exe','--silent','--show-error','--fail','--location','--retry','2','--max-time','15',url],capture_output=True)
        if result.returncode:return None
        data=result.stdout
        filename.write_bytes(data)
        filename.with_suffix(filename.suffix+'.source.json').write_text(json.dumps({'url':url,'sha256':hashlib.sha256(data).hexdigest()},indent=2),encoding='utf-8')
        return filename
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        for value in pool.map(download,[p+n for p in paths for n in candidates]):
            if value:found.append(value)
    if not found and 'Apache-2.0' in package['license'] and 'AND' not in package['license']:
        # Select the declared Apache option when the published crate supplies no
        # notice files and its code host is unavailable. Keep this explicit.
        text=cache/'Apache-2.0-standard.txt'
        if not text.exists():
            data=subprocess.check_output(['curl.exe','--silent','--show-error','--fail','--location','--retry','2','--max-time','20','https://www.apache.org/licenses/LICENSE-2.0.txt'])
            text.write_bytes(data)
        selected=cache/(package['name']+'-'+package['version']+'-LICENSE-APACHE-SELECTED')
        selected.write_bytes(text.read_bytes())
        selected.with_name(selected.name+'.source.json').write_text(json.dumps({'url':'https://www.apache.org/licenses/LICENSE-2.0.txt','sha256':hashlib.sha256(text.read_bytes()).hexdigest(),'declared_license':package['license'],'selected':'Apache-2.0','vcs_revision':rev},indent=2),encoding='utf-8')
        found=[selected]
        print('Selected declared Apache-2.0 option:',package['name'],rev)
    if not found:raise RuntimeError('Missing license files: '+package['name']+' '+rev)
    return found
chunks=['Rust dependency notices\nGenerated from Cargo.lock; includes build dependencies and their upstream license alternatives.\n']
for package in sorted(metadata['packages'],key=lambda p:(p['name'],p['version'])):
    if package['name']=='makudon-shuttle':continue
    base=pathlib.Path(package['manifest_path']).parent
    chunks.append('\n'+'='*72+'\n'+package['name']+' '+package['version']+'\nLicense: '+str(package['license'])+'\nAuthors: '+', '.join(package['authors'])+'\n'+str(package.get('repository') or package['source'])+'\n')
    files=[p for p in base.iterdir() if p.is_file() and (p.name.upper().startswith(('LICENSE','LICENCE','COPYING','NOTICE')) or str(p.relative_to(base))==package.get('license_file'))]
    if not files:files=fetch_missing(package,base)
    if package['name']=='epaint_default_fonts':files+=list((base/'fonts').glob('*.txt'))
    for path in sorted(files):chunks.append('\n--- '+path.name+' ---\n'+path.read_text(encoding='utf-8',errors='replace')+'\n')
out=root/'docs/licenses/rust-dependencies.txt'
out.write_text(''.join(chunks),encoding='utf-8')
print(f'{len(metadata["packages"])-1} dependency notices, {out.stat().st_size} bytes')
