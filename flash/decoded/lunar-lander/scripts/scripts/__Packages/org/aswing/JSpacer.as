class org.aswing.JSpacer extends org.aswing.Component
{
   var setPreferredSize;
   var ui;
   function JSpacer()
   {
      super();
      this.setPreferredSize(arguments[0],arguments[1]);
      this.updateUI();
   }
   function getUI()
   {
      return org.aswing.plaf.SpacerUI(this.ui);
   }
   function setUI(ui)
   {
      super.setUI(ui);
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.SpacerUI(org.aswing.UIManager.getUI(this)));
   }
   function getUIClassID()
   {
      return "SpacerUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicSpacerUI;
   }
   static function createHorizontalSpacer(width)
   {
      if(width == undefined)
      {
         width = 4;
      }
      var _loc1_ = new org.aswing.JSpacer();
      _loc1_.setPreferredSize(width,0);
      _loc1_.setMaximumSize(width,1.7976931348623157e+308);
      return _loc1_;
   }
   static function createVerticalSpacer(height)
   {
      if(height == undefined)
      {
         height = 4;
      }
      var _loc1_ = new org.aswing.JSpacer();
      _loc1_.setPreferredSize(0,height);
      _loc1_.setMaximumSize(1.7976931348623157e+308,height);
      return _loc1_;
   }
   static function createSolidSpacer(width, height)
   {
      if(width == undefined)
      {
         width = 4;
      }
      if(height == undefined)
      {
         height = 4;
      }
      var _loc1_ = new org.aswing.JSpacer();
      _loc1_.setPreferredSize(width,height);
      return _loc1_;
   }
}
