on(press){
   if(_parent.converts > 0)
   {
      _parent.SFXtrain.gotoAndPlay(2);
      _parent.addConverts(-1);
      _parent.archers++;
      archertext.gotoAndPlay(2);
      txtArchers.text = _parent.archers;
      if(_parent.archers < 9)
      {
         eval("archer" + _parent.archers)._visible = 1;
      }
   }
}
