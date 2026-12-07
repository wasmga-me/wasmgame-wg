class org.aswing.overflow.JToggleButton extends org.aswing.AbstractButton
{
   var setModel;
   var setName;
   var setUI;
   function JToggleButton(text, icon)
   {
      super(text,icon);
      this.setName("JToggleButton");
      this.setModel(new org.aswing.overflow.ToggleButtonModel());
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.ButtonUI(org.aswing.UIManager.getUI(this)));
   }
   function getUIClassID()
   {
      return "ToggleButtonUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.asw.ASWingToggleButtonUI;
   }
}
