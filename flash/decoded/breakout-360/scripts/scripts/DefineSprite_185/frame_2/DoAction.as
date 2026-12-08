_root[this._name add "s"]._visible = false;
_root.myScore += 15;
_root.brickcounter += 1;
if(1 < _root.brickcounter)
{
   _root.combibonus = _root.brickcounter * 10;
   _root.hithighlite._visible = true;
}
play();
