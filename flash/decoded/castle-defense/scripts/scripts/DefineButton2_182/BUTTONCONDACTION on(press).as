on(press){
   if(_parent.converts > 0)
   {
      _parent.SFXtrain.gotoAndPlay(2);
      _parent.addConverts(-1);
      _parent.craftsmen++;
      craftsmantext.gotoAndPlay(2);
      txtCraftsmen.text = _parent.craftsmen;
      if(_parent.craftsmen < 9)
      {
         eval("craftsmen" + _parent.craftsmen)._visible = 1;
      }
   }
}
