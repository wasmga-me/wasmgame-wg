on(press){
   if(_parent.converts > 0)
   {
      _parent.SFXtrain.gotoAndPlay(2);
      _parent.addConverts(-1);
      _parent.wizards++;
      _parent.manatotal = _parent.wizards * 100 + 400;
      _parent.manabar._xscale = Math.min(_parent.manatotal,2100) / 100 * 2;
      _parent.manabar._x = 250 + Math.min(_parent.manatotal,2100) / 100 * 2;
      _parent.manabar._visible = 1;
      wizardtext.gotoAndPlay(2);
      txtwizards.text = _parent.wizards;
      if(_parent.wizards < 9)
      {
         eval("wizard" + _parent.wizards)._visible = 1;
      }
   }
}
