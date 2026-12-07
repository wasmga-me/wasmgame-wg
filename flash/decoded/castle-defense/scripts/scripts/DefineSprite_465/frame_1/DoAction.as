_parent.ticks++;
var stickLoopMax = Math.min(int(_parent.ticks / _parent.stickrate) + 1 + _parent.stickmin,_parent.stickmax);
var i = _parent.stickmin;
while(i < stickLoopMax)
{
   _parent.sticksA[i].move();
   i++;
}
var i = 0;
while(i < 5)
{
   if(_parent.kamikazees[i] != 0)
   {
      _parent.moveKamikazee(i);
   }
   i++;
}
_parent.armorbar.gotoAndStop(101 - int(_parent.armor / _parent.armortotal * 100));
var i = 1;
while(i <= _parent.archers)
{
   if(random(20) == 0)
   {
      eval("_parent.castle.archer" + i).gotoAndPlay(10);
      if(random(5) == 0)
      {
         s = random(stickLoopMax) + 1;
         if(_parent.sticksA[s].mode == 0 || _parent.sticksA[s].mode == 1)
         {
            _parent.sticksA[s].mode = 12;
         }
      }
   }
   i++;
}
_parent.armor += _parent.craftsmen;
if(_parent.armor > _parent.armortotal)
{
   _parent.armor = _parent.armortotal;
}
_parent.manabar.gotoAndStop(101 - int(_parent.mana / _parent.manatotal * 100));
_parent.mana = Math.min(_parent.mana + _parent.wizards,_parent.manatotal);
if(_parent.wizards == 0)
{
   _parent.spell1._visible = 0;
}
else
{
   _parent.spell1._visible = 1;
}
if(_parent.wizards < 4)
{
   _parent.spell2._visible = 0;
}
else
{
   _parent.spell2._visible = 1;
}
if(_parent.wizards < 16)
{
   _parent.spell3._visible = 0;
}
else
{
   _parent.spell3._visible = 1;
}
if(_parent.mana < 300 && _parent.spellmode != 1)
{
   _parent.spell1._alpha = 25;
}
else
{
   _parent.spell1._alpha = 100;
}
if(_parent.mana < 800 && _parent.spellmode != 2)
{
   _parent.spell2._alpha = 25;
}
else
{
   _parent.spell2._alpha = 100;
}
if(_parent.mana < 2000 && _parent.spellmode != 3)
{
   _parent.spell3._alpha = 25;
}
else
{
   _parent.spell3._alpha = 100;
}
if(_parent.ticks == _parent.convertticks)
{
   _parent.convertticks = -1;
   _parent.beam._visible = 0;
   _parent.converttext.play();
   _parent.addConverts(1);
}
if(_parent.armor <= 0)
{
   _parent.gotoAndStop(55);
}
var i = 1;
while(i < 5)
{
   var x = eval("_parent.cloud" + i)._x;
   if(x < -60)
   {
      eval("_parent.cloud" + i)._x = 620;
      eval("_parent.cloud" + i)._y = random(100);
      _parent.cloudvel[i] = random(10) / 20 + 1;
      if(i > 2)
      {
         _parent.cloudvel[i] /= 2;
      }
   }
   eval("_parent.cloud" + i)._x -= _parent.cloudvel[i];
   i++;
}
