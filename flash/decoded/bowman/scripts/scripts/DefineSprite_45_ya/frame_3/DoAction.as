frag = 30;
if(com)
{
   _root.hitresult = this._x - _root.hito._x;
}
if(_root.wind != 0)
{
   _root.wind += Math.random() * 0.2 - 0.1;
   if(Math.abs(_root.wind) > 0.5)
   {
      _root.wind = _root.wind / Math.abs(_root.wind) * 0.5;
   }
}
tikazu = 0;
if(_root.hitoHP <= 0 || _root.hito2HP <= 0)
{
   sinifrag = true;
   tikazu = 40;
   frag += 50;
}
i = 1;
while(i < sibuki + tikazu)
{
   _root.tidep += 1000;
   _root.attachMovie("ti","ti" + _root.tidep,_root.tidep);
   _root["ti" + _root.tidep]._x = this._x;
   _root["ti" + _root.tidep]._y = this._y;
   _root["ti" + _root.tidep].addx = addx * 4 / i + (- addx) * tikazu / 25;
   _root["ti" + _root.tidep].addy = addy * 3 * Math.random() - 0.5 - tikazu * 2 / (i + 10);
   min = Math.random() * 80;
   _root["ti" + _root.tidep]._xscale = _xscale - min;
   _root["ti" + _root.tidep]._yscale = _yscale - min;
   _root["ti" + _root.tidep].okure = i;
   i++;
}
this.onEnterFrame = function()
{
   syori();
};
