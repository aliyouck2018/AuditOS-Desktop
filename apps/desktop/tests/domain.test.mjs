import test from 'node:test';
import assert from 'node:assert/strict';
import {canPack,defaultCabinet,validateCabinet,themeValue} from '../src/domain.ts';
test('standard: sector packs denied, enterprise allowed',()=>{assert.equal(canPack('standard','banking'),false);assert.equal(canPack('standard','insurance'),false);assert.equal(canPack('standard','syscohada'),true);assert.equal(canPack('enterprise','banking'),true);assert.equal(canPack('enterprise','insurance'),true)});
test('configuration required fields, valid country/currency pair',()=>{assert.ok(validateCabinet(defaultCabinet,0));const c={...defaultCabinet,name:'Fictif',actor:'Démo'};assert.equal(validateCabinet(c,0),null);assert.ok(validateCabinet({...c,currency:'XOF'},0));assert.ok(validateCabinet({...c,name:'x'.repeat(141)},0))});
test('system theme follows OS, explicit themes override OS',()=>{assert.equal(themeValue('system',true),'dark');assert.equal(themeValue('system',false),'light');assert.equal(themeValue('light',true),'light');assert.equal(themeValue('dark',false),'dark')});
