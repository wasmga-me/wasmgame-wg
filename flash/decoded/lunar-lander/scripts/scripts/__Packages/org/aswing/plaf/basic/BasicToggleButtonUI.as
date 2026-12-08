class org.aswing.plaf.basic.BasicToggleButtonUI extends org.aswing.plaf.basic.BasicButtonUI
{
   static var toggleButtonUI;
   static var propertyPrefix = "ToggleButton.";
   function BasicToggleButtonUI()
   {
      super();
   }
   static function createInstance(c)
   {
      if(toggleButtonUI == null)
      {
         toggleButtonUI = new org.aswing.plaf.basic.BasicToggleButtonUI();
      }
      return toggleButtonUI;
   }
   function getPropertyPrefix()
   {
      return propertyPrefix;
   }
   function getTextShiftOffset()
   {
      return 0;
   }
   function paintIcon(b, g, iconRect)
   {
      var _loc4_ = b.getModel();
      var _loc2_ = b.getIcon();
      if(!_loc4_.isEnabled())
      {
         if(_loc4_.isSelected())
         {
            _loc2_ = b.getDisabledSelectedIcon();
         }
         else
         {
            _loc2_ = b.getDisabledIcon();
         }
      }
      else if(_loc4_.isPressed())
      {
         _loc2_ = b.getPressedIcon();
         if(_loc2_ == null)
         {
            _loc2_ = b.getSelectedIcon();
         }
      }
      else if(_loc4_.isSelected())
      {
         if(b.isRollOverEnabled() && _loc4_.isRollOver())
         {
            _loc2_ = b.getRollOverSelectedIcon();
            if(_loc2_ == null)
            {
               _loc2_ = b.getSelectedIcon();
            }
         }
         else
         {
            _loc2_ = b.getSelectedIcon();
         }
      }
      else if(b.isRollOverEnabled() && _loc4_.isRollOver())
      {
         _loc2_ = b.getRollOverIcon();
      }
      if(_loc2_ == null)
      {
         _loc2_ = b.getIcon();
      }
      this.unistallLastPaintIcon(b,_loc2_);
      _loc2_.paintIcon(b,g,iconRect.x,iconRect.y);
      this.setJustPaintedIcon(b,_loc2_);
   }
   function paintBackGround(com, g, b)
   {
      super.paintBackGround(com,g,b);
   }
}
