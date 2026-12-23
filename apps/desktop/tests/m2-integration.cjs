// Test-only transport through the real Rust LocalService and SQLCipher.
// Requires Playwright, an extracted Chromium, Vite preview, and cargo build --example integration_driver.
const { chromium } = require('playwright');
const { spawn } = require('node:child_process');
const { createInterface } = require('node:readline');
const { mkdtempSync, readFileSync, rmSync } = require('node:fs');
const { tmpdir } = require('node:os');
const path = require('node:path');
const assert = require('node:assert/strict');
const dir = mkdtempSync(path.join(tmpdir(), 'auditos-m2-test-'));
const executable = process.env.AUDITOS_DRIVER;
assert(executable, 'Set AUDITOS_DRIVER');
function startDriver() {
  const proc = spawn(executable, ['--fixture-dir', dir], { stdio: ['pipe','pipe','inherit'] });
  const waiters = [];
  createInterface({ input:proc.stdout }).on('line', l => {
    const waiter = waiters.shift();
    if (waiter) waiter.resolve(JSON.parse(l));
  });
  proc.on('exit', () => waiters.splice(0).forEach(w => w.reject(new Error('Driver exited'))));
  return {
    call(command,args) { return new Promise((resolve,reject) => { waiters.push({resolve,reject}); proc.stdin.write(JSON.stringify({command,args})+'\n'); }); },
    close() { return new Promise(resolve=>{proc.once('exit',resolve);proc.stdin.end()}); }
  };
}
(async()=>{
  let driver = startDriver(), browser;
  try {
    browser = await chromium.launch({ executablePath:process.env.CHROMIUM_PATH, args:['--no-sandbox'], headless:true });
    const page = await browser.newPage({viewport:{width:1366,height:768}, acceptDownloads:true});
    const errors=[];
    page.on('pageerror', e=>errors.push(String(e)));
    await page.exposeFunction('fixtureInvoke',(name,args)=>driver.call(name,args));
    await page.addInitScript(()=>{window.__TAURI__={core:{invoke:async(name,args)=>{const r=await window.fixtureInvoke(name,args);if(!r.ok)throw r.error;return r.value;}}}});
    const button=(name)=>page.getByRole('button',{name,exact:true});
    const nav=async name=>page.locator('.sidebar').getByRole('button',{name,exact:true}).click();
    const dialog=()=>page.getByRole('dialog');
    const fill=(name,v)=>dialog().locator('[name="'+name+'"]').fill(v);
    const select=(name,v)=>dialog().locator('[name="'+name+'"]').selectOption(v);
    const submit=()=>dialog().getByRole('button',{name:'Enregistrer',exact:true}).click();
    const gone=()=>dialog().waitFor({state:'hidden'});
    const see=async text=>page.getByText(text,{exact:true}).first().waitFor();
    await page.goto(process.env.AUDITOS_PREVIEW_URL || 'http://127.0.0.1:4173');
    await page.getByLabel(/Nom du cabinet/).fill('Cabinet Horizon Audit');
    await page.getByLabel(/Utilisateur local/).fill('Alex Test');
    await button('Continuer').click();
    await button('Continuer').click();
    await button('Démarrer AuditOS').click();
    await see('Vos engagements');
    await nav('Clients'); await button('Nouveau client').click();
    for(const [k,v] of Object.entries({code:'HZN-001',name:'SOCAM Industries SA',sector:'Industrie',identifier:'CM-TEST-2026',notes:'Contrôle interne à documenter.'})) await fill(k,v);
    await submit(); await gone(); await see('SOCAM Industries SA');
    await button('Nouvelle version').click(); await fill('notes','Notes révisées de contrôle interne.');await submit();await gone();await see('Version 2');
    await button('Reprendre').click();await submit();await gone();await see('Version 3');
    const pdf=Buffer.from('%PDF-1.7\nAuditOS fixture v1\n%%EOF');
    await button('Ajouter').click();
    await dialog().locator('[name=file]').setInputFiles({name:'statuts.pdf',mimeType:'application/pdf',buffer:pdf});
    await submit();await gone();await see('statuts.pdf');
    const downloaded=page.waitForEvent('download');await button('Original').click();
    assert.deepEqual(readFileSync(await (await downloaded).path()),pdf);
    await button('Versionner').click();
    await dialog().locator('[name=file]').setInputFiles({name:'statuts.pdf',mimeType:'application/pdf',buffer:Buffer.from('%PDF-1.7\nAuditOS fixture v2\n%%EOF')});
    await submit();await gone();
    await page.locator('.doc-line').nth(1).waitFor();
    await nav('Équipe'); await button('Collaborateur').click();
    await fill('name','Marie Test');await select('role','manager');await submit();await gone();await see('Marie Test');
    await nav('Engagements');await button('Nouvelle mission').click();
    await dialog().locator('[name=client]').selectOption({label:'SOCAM Industries SA'});
    await fill('reference','AUD-2026-001');await fill('mandate','2026–2028');
    await fill('start','2026-01-01');await fill('end','2026-12-31');await fill('due','2027-06-30');
    await dialog().locator('[name=lead]').selectOption({label:'Marie Test'});
    assert(await dialog().locator('option[value=banking]').evaluate(el=>el.disabled));
    assert(await dialog().locator('option[value=insurance]').evaluate(el=>el.disabled));
    await submit();await gone();await see('Étapes de la mission');
    await page.locator('.business-tabs').getByRole('button',{name:'Planning',exact:true}).click();
    await button('Nouveau jalon').waitFor();assert(await button('Nouveau jalon').isDisabled());
    await page.locator('.business-tabs').getByRole('button',{name:'Acceptation et maintien',exact:true}).click();
    await button('Documenter la décision').click();await select('independence','issue');await select('conflict','clear');await select('decision','accept');await fill('rationale','Test de blocage puis décision documentée.');
    await submit();await dialog().getByRole('alert').getByText(/Acceptation bloquée/).waitFor();
    await select('independence','clear');await submit();await gone();await see('Décision enregistrée');
    await page.locator('.business-tabs').getByRole('button',{name:'Planning',exact:true}).click();
    await button('Nouveau jalon').click();await fill('title','Revue des comptes');await dialog().locator('[name=actor]').selectOption({label:'Marie Test'});await submit();await gone();await see('Revue des comptes');
    await button('Terminer').click();await see('Terminé');
    if(process.env.AUDITOS_TEST_M3==='1'){
      await page.locator('.business-tabs').getByRole('button',{name:'Données comptables',exact:true}).click();
      await button('Nouvel import').click();
      const contents=Buffer.from('Cabinet fictif\nExercice 2026\nCompte;Date;Libelle;Debit;Credit\n'+('001;01/01/2026;VENTE-A;100;\n701;01/01/2026;VENTE-A;;100\n').repeat(60));
      await page.getByLabel('Fichier Grand Livre').setInputFiles({name:'grand-livre.csv',mimeType:'text/csv',buffer:contents});
      await button('Continuer').click();
      await page.getByLabel('Ligne d’en-tête').fill('3');
      await button('Lire la structure').click();
      await page.getByText(/120 lignes · SHA-256/).waitFor();
      await button('Continuer').click();
      await button('Mapping automatique').click();
      await button('Continuer').click();
      await button('Continuer').click();
      await see('Contrôles techniques réussis. La concordance comptable reste à vérifier.');
      await page.getByLabel('Nom du profil').fill('GL fictif');
      await button('Enregistrer le profil').click();await see('Profil enregistré.');
      await button('Continuer').click();
      assert(await button('Continuer').isDisabled());
      await page.getByLabel('Justification obligatoire pour poursuivre').fill('Balance indépendante en attente.');
      await button('Continuer').click();
      await button('Confirmer l’import').click();
      await see('V1 · grand-livre.csv');
      const download=page.waitForEvent('download');await button('Original').click();
      assert.deepEqual(readFileSync(await (await download).path()),contents);
      await button('Explorer').click();await see('1–50 sur 120');
      await page.getByLabel('Compte exact').fill('001');await button('Filtrer').click();await see('1–50 sur 60');
      await button('Suivant').click();await see('51–60 sur 60');
      await button('Retour aux imports').click();
      await button('Nouvel import').click();
      await page.getByLabel('Fichier Grand Livre').setInputFiles({name:'invalide.csv',mimeType:'text/csv',buffer:Buffer.from('Cabinet fictif\nExercice 2026\nCompte;Date;Libelle;Debit;Credit\n001;31/02/2026;A;100;\n701;01/01/2026;A;;100\n')});
      await button('Continuer').click();await page.getByLabel('Ligne d’en-tête').fill('3');await button('Continuer').click();
      await page.getByLabel('Profil réutilisable compatible').selectOption({label:'GL fictif'});
      await button('Continuer').click();await button('Continuer').click();
      await see('Import bloqué : corrigez les règles ou le fichier source.');assert(await button('Continuer').isDisabled());
      await button('Annuler l’import').click();await see('V1 · grand-livre.csv');
      await button('Rapprochements / analyses').click();
      const refFile=page.getByLabel('Fichier indépendant CSV / XLSX');
      await refFile.setInputFiles({name:'balance.csv',mimeType:'text/csv',buffer:Buffer.from('Compte;Debit;Credit\n001;6000;0\n701;0;6000\n')});
      await button('Lire la structure').click();
      await page.getByLabel('Compte',{exact:true}).selectOption('0');await page.getByLabel('Débit',{exact:true}).selectOption('1');await page.getByLabel('Crédit',{exact:true}).selectOption('2');
      await page.getByLabel('Périmètre comparable confirmé et justification').fill('Exercice et source indépendants fictifs');
      await button('Calculer le rapprochement').click();await see('GL / Balance — résultat enregistré');
      await button('Recalculer / vérifier').click();await page.getByText(/Recalcul identique/).waitFor();
      await button('Rapprochement bancaire').click();
      await refFile.setInputFiles({name:'bank.csv',mimeType:'text/csv',buffer:Buffer.from('Date;Montant\n01/01/2026;100\n')});
      await button('Lire la structure').click();await page.getByLabel('Date',{exact:true}).selectOption('0');await page.getByLabel('Montant signé').selectOption('1');
      await page.getByLabel('Compte bancaire GL').fill('001');await page.getByLabel('Périmètre comparable confirmé et justification').fill('Test compte fictif');
      await button('Calculer le rapprochement').click();await see('Rapprochement bancaire — résultat enregistré');
      await button('Sélectionner').first().click();await page.getByLabel('Justification',{exact:true}).first().fill('Appariement fictif confirmé');
      await button('Confirmer l’appariement').click();await see('Groupes confirmés · 1');
      await button('Analyses comptables').click();await button('Exécuter les analyses').click();await see('Analyses comptables — résultat enregistré');
      await page.getByLabel('Objet / ligne').fill('Doublons');await page.getByLabel('Justification',{exact:true}).fill('À vérifier');await button('Enregistrer la décision').click();await see('Historique des décisions · 1');
      await button('Recalculer / vérifier').click();await page.getByText(/Recalcul identique/).waitFor();
      console.log('PASS M3.5–6: balance, rapprochement bancaire, analyses, décision et replay');
      await button('Retour aux imports').click();
      console.log('PASS M3: sept étapes, profil, écritures exactes, original, pagination/filtre, rejet anomalies');
    }
    await page.getByLabel('Thème').selectOption('dark');
    assert.equal(await page.locator('html').getAttribute('data-theme'),'dark');
    await button('Masquer ou afficher le menu').click();await page.locator('.sidebar').waitFor({state:'hidden'});
    await button('Masquer ou afficher le menu').click();await nav('Journal d’activité');await see('Opérations métier');
    await driver.close();driver=startDriver();await page.reload();await see('Vos engagements');await nav('Engagements');await see('AUD-2026-001');
    await button('Ouvrir').click();await see('Étapes de la mission');
    await page.locator('.business-tabs').getByRole('button',{name:'Planning',exact:true}).click();await see('Revue des comptes');await see('Terminé');
    assert.equal(await page.locator('html').getAttribute('data-theme'),'dark');
    if(process.env.AUDITOS_TEST_M3==='1'){
      await page.locator('.business-tabs').getByRole('button',{name:'Données comptables',exact:true}).click();
      await see('V1 · grand-livre.csv');await button('Explorer').click();await see('1–50 sur 120');
      console.log('PASS M3: dataset réel conservé après redémarrage');
    }
    await nav('Clients');await see('SOCAM Industries SA');await see('Version 3');await page.locator('.doc-line').nth(1).waitFor();
    assert.deepEqual(errors,[]);
    console.log('PASS: onboarding, client, notes/réutilisation, pièces originales/versionnées, équipe, packs, acceptation, planning, thème, menu, journal, persistance après redémarrage; 0 erreur JS');
  } catch(e){if(browser){const p=browser.contexts()[0]?.pages()[0];if(p)console.error((await p.locator('body').innerText()).slice(-6000))}throw e;} finally {
    if(browser)await browser.close();
    await driver.close();
    rmSync(dir,{recursive:true,force:true});
  }
})().catch(e=>{console.error(e);process.exitCode=1;});
