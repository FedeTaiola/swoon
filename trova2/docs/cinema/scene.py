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
 'eroe': ('notte', dict(sole=.6, STAGE='tray-quick', MOUSE='0.62,0.6'), '''
wait 700
to Start 650
to 0.63,0.965 900
to Start 700
open start
wait 800
type note
wait 1000
close
wait 450
to 0.12,0.965 750
open quick
wait 850
to Volume_di@0.93 550
wait 250
open sound
wait 1000
open quick
wait 750
close
to 0.86,0.965 900
open home
wait 700
weeks 164
wait 900
close
to 0.62,0.6 800
wait 500
'''),
 'companion': ('sera', dict(sole=.8, MOUSE='0.55,0.7'), '''
wait 900
say pill-toast
wait 1900
say pill-code
wait 1100
to 0.29,0.965 600
click
say pill-copied
wait 1900
quiet
wait 700
to Assistente 350
wait 700
open assist
wait 2600
close
wait 500
to 0.55,0.7 700
wait 600
'''),
 'apre': ('notte', dict(sole=.2, STAGE='tray-quick', OPEN='quick', MOUSE='0.22,0.75'), '''
wait 500
to Musica@0.1 500
wait 300
to Processore@0.8 500
wait 200
to Volume_di@0.93 450
wait 300
open sound
wait 1300
open quick
wait 800
to Faro 500
wait 600
to 0.22,0.75 600
wait 400
'''),
 'rete': ('notte', dict(sole=.2, STAGE='tray-quick', OPEN='quick', MOUSE='0.22,0.75'), '''
wait 500
to Musica@0.1 600
wait 200
open music
wait 1300
open quick
wait 800
to Reti@0.9 550
wait 200
open wifi
wait 1300
open quick
wait 800
to 0.22,0.75 700
wait 400
'''),
 'misure': ('notte', dict(sole=.2, STAGE='tray-quick', OPEN='quick', MOUSE='0.22,0.75'), '''
wait 400
to Cambia 600
wait 350
open sizes
wait 700
to Misura_di_Musica@0.3 500
drag 0 190 850
wait 550
drag 0 -190 750
wait 450
to Fatto 550
open quick
wait 700
to 0.22,0.75 500
wait 300
'''),
 'cerca': ('mattina', dict(sole=.62, LIGHT=1, MOUSE='0.62,0.6'), '''
wait 500
to Start 700
open start
wait 1100
type note
wait 900
down
wait 350
down
wait 700
clear
wait 300
type 1200*1,22
wait 1300
clear
wait 300
type yt_lofi
wait 1200
clear
wait 400
close
to 0.62,0.6 600
wait 300
'''),
 'giorno': ('mattina', dict(sole=.8, LIGHT=1, MOUSE='0.7,0.7'), '''
wait 400
to 0.86,0.965 600
open home
wait 1000
to 0.88,0.4 500
weeks 164
wait 900
weeks 164
wait 900
weeks -328
wait 1000
to 0.7,0.7 600
close now
wait 900
'''),
 'copia': ('sera', dict(sole=.7, STAGE='clips', MOUSE='0.75,0.4'), '''
wait 300
open clips
wait 1000
down
wait 650
down
wait 650
down
wait 650
down
wait 650
down
wait 900
close
wait 700
'''),
}
if __name__ == '__main__':
    for n in sys.argv[1:] or [*SCENE, 'umori']:
        if n == 'umori': gira(n, 'notte', '', prova='moods'); continue
        m, e, c = SCENE[n]
        if gira(n, m, c, 1920, 1200, SCALE=1.5, **e): foglio(n, 20, 480, 4)
