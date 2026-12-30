"""Le scene: sfondo, posizione del sole e mouse, poi i passi. Una alla volta, o i fotogrammi saltano.
python scene.py [nomi]     senza nomi, tutte"""
import sys
from gira import *
SCENE = {
 'lettere': ('notte', dict(sole=.6, MOUSE='0.62,0.6'), '''
wait 300
open start
apps
wait 900
letter 0.3
wait 700
letter 0.75
wait 900
letters-end
wait 700
'''),
 'velocita': ('notte', dict(sole=.2, STAGE='tray-quick', OPEN='wifi', MOUSE='0.22,0.75'), '''
wait 500
test 40
wait 900
test 180
wait 700
test 0
wait 900
'''),
 'marea': ('notte', dict(sole=.2, STAGE='tray-quick', OPEN='quick', MOUSE='0.6,0.5'), '''
wait 500
open sound
wait 1100
volume 0.95 700
wait 1100
volume 0 700
wait 1100
light 0.1
wait 700
open quick
wait 900
'''),
 'evento': ('mattina', dict(sole=.8, LIGHT=1, OPEN='home', MOUSE='0.7,0.3'), '''
wait 500
event Riunione
wait 800
event Riunione
wait 800
'''),
 'companion': ('sera', dict(SCALE=4/3, sole=.68, MOUSE='0.62,0.78'), '''
wait 700
say pill-toast
wait 1700
say pill-code
wait 900
to Copia 600
click
say pill-copied
wait 1200
quiet
wait 700
say pill-puntini
wait 1100
to Porta_il_caricatore 500
wait 250
open punto
wait 2300
close
quiet
wait 300
to 0.62,0.78 600
wait 500
'''),
 'notizie': ('sera', dict(SCALE=4/3, sole=.68, MOUSE='0.62,0.6'), '''
wait 500
say pill-scena
wait 700
open assist
wait 1800
close
wait 600
say pill-pioggia
wait 700
open punto
wait 1400
close
quiet
wait 500
say pill-next
wait 700
open next
wait 1300
close
quiet
wait 600
'''),
 'pagine': ('sera', dict(SCALE=4/3, sole=.68, MOUSE='0.62,0.6'), '''
wait 300
say pill-timer
wait 600
open timer
wait 1000
close
wait 500
say pill-volume
wait 600
open level
wait 1000
close
wait 500
say pill-toast
wait 600
open note
wait 1000
close
quiet
wait 500
open assist
wait 1000
close
wait 500
'''),
 'risposte': ('sera', dict(SCALE=4/3, sole=.68, MOUSE='0.62,0.6'), '''
wait 500
open assist
wait 1100
voce attesa
wait 700
voce breve
wait 1100
comp chiedi_che_impegni_ho_domani?
wait 1700
voce scrivi
wait 900
comp pensa
wait 1300
comp chiedi_perché_il_cielo_è_blu?
wait 2200
comp
wait 700
close
wait 500
'''),
 'apre': ('notte', dict(sole=.2, STAGE='tray-quick', OPEN='quick', MOUSE='0.22,0.8'), '''
wait 500
to Volume_di@0.93 600
wait 250
open sound
wait 1000
to Volume@0.5 450
volume 0.95 900 0 -110
wait 250
volume 0.35 900 0 190
wait 300
to Luminosità@0.5 450
light 0.15 1000 170
wait 300
light 0.85 1000 -220
wait 500
to 0.17,0.7 400
open quick
wait 900
'''),
 'rete': ('notte', dict(sole=.2, STAGE='tray-quick', OPEN='quick', MOUSE='0.22,0.8'), '''
wait 700
to Reti@0.9 600
wait 250
open wifi
wait 900
to Prova 600
click
test 60
wait 900
test 240
wait 900
test 310
wait 1000
test 0
wait 1200
to 0.17,0.6 500
open quick
wait 900
'''),
 'misure': ('notte', dict(sole=.2, STAGE='tray-quick', OPEN='quick', MOUSE='0.22,0.75'), '''
wait 900
to Cambia 700
wait 350
open sizes
wait 800
to Misura_di_Musica@0.3 600
drag 0 170 950
wait 600
drag 0 -170 850
wait 600
to Fatto 600
open quick
wait 900
to 0.22,0.75 500
wait 700
'''),
 'cerca': ('mattina', dict(SCALE=4/3, sole=.8, LIGHT=1, MOUSE='0.62,0.75'), '''
wait 500
to Start 650
open start
wait 1000
type note
wait 1100
clear
wait 250
type 1200*1,22
wait 1200
clear
wait 250
type oggi+90
wait 1300
clear
wait 300
apps
wait 700
letter 0.3
wait 700
letter 0.75
wait 800
letters-end
wait 700
close
to 0.62,0.75 500
wait 400
'''),
 'giorno': ('mattina', dict(sole=.3, LIGHT=1, MOUSE='0.7,0.7'), '''
wait 400
to 0.86,0.965 600
open home
wait 1000
to 0.88,0.4 500
weeks 164
wait 900
weeks -164
wait 900
event Riunione
wait 1500
event Riunione
wait 900
to 0.7,0.7 600
close now
wait 900
'''),
 'copia': ('sera', dict(sole=.75, STAGE='clips', MOUSE='0.75,0.4'), '''
wait 300
open clips
wait 1250
down
wait 1100
down
wait 1100
down
wait 1100
down
wait 1100
down
wait 900
close
wait 700
'''),
 'benvenuto': ('mattina', dict(SCALE=4/3, sole=.75, MOUSE='0.6,0.7'), '''
wait 300
open welcome0
wait 900
open welcome1
wait 700
pacchetto 2
wait 500
open welcome2
wait 700
open welcome3
arriva 0.1
wait 300
arriva 0.3
wait 300
arriva 0.7
wait 600
open start
wait 900
galleria
wait 900
galleria via
wait 700
'''),
}
if __name__ == '__main__':
    for n in sys.argv[1:] or [*SCENE, 'umori']:
        if n == 'umori': gira(n, 'notte', '', prova='moods'); continue
        m, e, c = SCENE[n]
        if gira(n, m, c, 1920, 1200, **{'SCALE': 1.6, **e}): foglio(n, 20, 480, 4)
