class org.aswing.overflow.ComponentDecorator
{
   var mcMap;
   var tfMap;
   function ComponentDecorator()
   {
      this.mcMap = new org.aswing.util.HashMap();
      this.tfMap = new org.aswing.util.HashMap();
   }
   static function get creater()
   {
      return org.aswing.ElementCreater.getInstance();
   }
   static function removeIconWhenNextPaint(com, icon)
   {
      var _loc1_ = new Object();
      _loc1_[org.aswing.Component.ON_PAINT] = org.aswing.util.Delegate.create(org.aswing.overflow.ComponentDecorator,_removeIcon,icon,_loc1_);
      com.addEventListener(_loc1_);
   }
   static function _removeIcon(source, icon, listener)
   {
      var _loc1_ = source;
      icon.uninstallIcon(_loc1_);
      _loc1_.removeEventListener(listener);
   }
   static function removeBorderWhenNextPaint(com, border)
   {
      var _loc1_ = new Object();
      _loc1_[org.aswing.Component.ON_PAINT] = org.aswing.util.Delegate.create(org.aswing.overflow.ComponentDecorator,_removeBorder,border,_loc1_);
      com.addEventListener(_loc1_);
   }
   static function _removeBorder(source, border, listener)
   {
      var _loc1_ = source;
      border.uninstallBorder(_loc1_);
      _loc1_.removeEventListener(listener);
   }
   function createDecorateMC(c)
   {
      var _loc2_ = c.createMovieClip("decorator");
      if(org.aswing.util.MCUtils.isMovieClipExist(_loc2_))
      {
         this.mcMap.put(c.getID(),_loc2_);
         return _loc2_;
      }
      return null;
   }
   function createDecorateTextField(c)
   {
      var _loc2_ = c.createTextField("decor_txt");
      if(org.aswing.util.MCUtils.isTextFieldExist(_loc2_))
      {
         this.tfMap.put(c.getID(),_loc2_);
         return _loc2_;
      }
      return null;
   }
   function attachDecrateMC(c, linkage)
   {
      var _loc2_ = c.attachMovieClip(linkage,"deco_att");
      if(org.aswing.util.MCUtils.isMovieClipExist(_loc2_))
      {
         this.mcMap.put(c.getID(),_loc2_);
         return _loc2_;
      }
      return null;
   }
   function getCreateDecorateMC(c)
   {
      var _loc2_ = this.getDecorateMC(c);
      if(!org.aswing.util.MCUtils.isMovieClipExist(_loc2_))
      {
         return this.createDecorateMC(c);
      }
      return _loc2_;
   }
   function getCreateDecorateTextField(c)
   {
      var _loc2_ = this.getDecorateTextField(c);
      if(_loc2_ == null || _loc2_.toString() == null)
      {
         return this.createDecorateTextField(c);
      }
      return _loc2_;
   }
   function getAttachDecorateMC(c, linkage)
   {
      var _loc2_ = this.getDecorateMC(c);
      if(!org.aswing.util.MCUtils.isMovieClipExist(_loc2_))
      {
         return this.attachDecrateMC(c,linkage);
      }
      return _loc2_;
   }
   function getDecorateMC(c)
   {
      return MovieClip(this.mcMap["get"](c.getID()));
   }
   function getDecorateTextField(c)
   {
      return TextField(this.tfMap["get"](c.getID()));
   }
   function removeDecorateMC(c)
   {
      var _loc2_ = MovieClip(this.mcMap.remove(c.getID()));
      _loc2_.unloadMovie();
      _loc2_.removeMovieClip();
   }
   function removeDecorateTextField(c)
   {
      var _loc2_ = TextField(this.tfMap.remove(c.getID()));
      _loc2_.unloadMovie();
      _loc2_.removeMovieClip();
   }
   function uninstallDecorate(com)
   {
      this.uninstallDecorateExtra(com);
      this.removeDecorateMC(com);
      this.removeDecorateTextField(com);
   }
   function uninstallDecorateExtra(com)
   {
   }
}
