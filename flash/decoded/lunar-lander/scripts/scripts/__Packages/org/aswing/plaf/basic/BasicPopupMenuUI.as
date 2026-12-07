class org.aswing.plaf.basic.BasicPopupMenuUI extends org.aswing.plaf.PopupMenuUI
{
   var popupMenu;
   function BasicPopupMenuUI()
   {
      super();
   }
   function installUI(c)
   {
      this.popupMenu = org.aswing.overflow.JPopupMenu(c);
      this.installDefaults();
      this.installListeners();
   }
   function uninstallUI(c)
   {
      this.popupMenu = org.aswing.overflow.JPopupMenu(c);
      this.uninstallDefaults();
      this.uninstallListeners();
   }
   function installDefaults()
   {
      var _loc2_ = "PopupMenu.";
      org.aswing.LookAndFeel.installColorsAndFont(this.popupMenu,_loc2_ + "background",_loc2_ + "foreground",_loc2_ + "font");
      org.aswing.LookAndFeel.installBorder(this.popupMenu,_loc2_ + "border");
      org.aswing.LookAndFeel.installBasicProperties(this.popupMenu,_loc2_);
      var _loc3_ = this.popupMenu.getLayout();
      if(_loc3_ == null || _loc3_ instanceof org.aswing.plaf.UIResource)
      {
         this.popupMenu.setLayout(new org.aswing.plaf.basic.DefaultMenuLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      }
   }
   function installListeners()
   {
   }
   function uninstallDefaults()
   {
      org.aswing.LookAndFeel.uninstallBorder(this.popupMenu);
   }
   function uninstallListeners()
   {
   }
   function processKeyEvent(code)
   {
      var _loc3_ = org.aswing.MenuSelectionManager.defaultManager();
      var _loc2_ = _loc3_.getSelectedPath();
      if(_loc2_[_loc2_.length - 1] != this.popupMenu)
      {
         return undefined;
      }
      var _loc4_;
      var _loc8_;
      var _loc7_;
      var _loc5_;
      var _loc9_;
      var _loc6_;
      if(_loc3_.isPrevPageKey(code))
      {
         if(_loc2_.length > 2)
         {
            _loc2_.pop();
         }
         if(_loc2_.length == 2 && !(_loc2_[0] instanceof org.aswing.overflow.JPopupMenu))
         {
            _loc4_ = org.aswing.MenuElement(_loc2_[0]);
            _loc8_ = _loc3_.prevSubElement(_loc4_,org.aswing.MenuElement(_loc2_[1]));
            _loc2_.pop();
            _loc2_.push(_loc8_);
            if(_loc8_.getSubElements().length > 0)
            {
               _loc7_ = org.aswing.MenuElement(_loc8_.getSubElements()[0]);
               _loc2_.push(_loc7_);
               if(_loc7_.getSubElements().length > 0)
               {
                  _loc2_.push(_loc7_.getSubElements()[0]);
               }
            }
         }
         else
         {
            _loc5_ = this.popupMenu.getSubElements();
            if(_loc5_.length > 0)
            {
               _loc2_.push(_loc5_[_loc5_.length - 1]);
            }
         }
         _loc3_.setSelectedPath(_loc2_);
      }
      else if(_loc3_.isNextPageKey(code))
      {
         _loc4_ = org.aswing.MenuElement(_loc2_[0]);
         if(_loc4_.getSubElements().length > 1 && !(_loc4_ instanceof org.aswing.overflow.JPopupMenu))
         {
            _loc9_ = _loc3_.nextSubElement(_loc4_,org.aswing.MenuElement(_loc2_[1]));
            _loc2_ = [_loc4_];
            _loc2_.push(_loc9_);
            if(_loc9_.getSubElements().length > 0)
            {
               _loc6_ = org.aswing.MenuElement(_loc9_.getSubElements()[0]);
               _loc2_.push(_loc6_);
               if(_loc6_.getSubElements().length > 0)
               {
                  _loc2_.push(_loc6_.getSubElements()[0]);
               }
            }
         }
         else
         {
            _loc5_ = this.popupMenu.getSubElements();
            if(_loc5_.length > 0)
            {
               _loc2_.push(_loc5_[0]);
            }
         }
         _loc3_.setSelectedPath(_loc2_);
      }
      else if(_loc3_.isNextItemKey(code))
      {
         _loc5_ = this.popupMenu.getSubElements();
         if(_loc5_.length > 0)
         {
            if(_loc3_.isPrevItemKey(code))
            {
               _loc2_.push(_loc5_[_loc5_.length - 1]);
            }
            else
            {
               _loc2_.push(_loc5_[0]);
            }
         }
         _loc3_.setSelectedPath(_loc2_);
      }
   }
   static function getFirstPopup()
   {
      var _loc4_ = org.aswing.MenuSelectionManager.defaultManager();
      var _loc2_ = _loc4_.getSelectedPath();
      var _loc3_ = null;
      var _loc1_ = 0;
      while(_loc3_ == null && _loc1_ < _loc2_.length)
      {
         if(_loc2_[_loc1_] instanceof org.aswing.overflow.JPopupMenu)
         {
            _loc3_ = _loc2_[_loc1_];
         }
         _loc1_ = _loc1_ + 1;
      }
      return _loc3_;
   }
   static function getLastPopup()
   {
      var _loc4_ = org.aswing.MenuSelectionManager.defaultManager();
      var _loc2_ = _loc4_.getSelectedPath();
      var _loc3_ = null;
      var _loc1_ = _loc2_.length - 1;
      while(_loc3_ == null && _loc1_ >= 0)
      {
         if(_loc2_[_loc1_] instanceof org.aswing.overflow.JPopupMenu)
         {
            _loc3_ = _loc2_[_loc1_];
         }
         _loc1_ = _loc1_ - 1;
      }
      return _loc3_;
   }
}
