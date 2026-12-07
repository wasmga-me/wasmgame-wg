class org.aswing.JButton extends org.aswing.AbstractButton
{
   var setName;
   function JButton(text, icon)
   {
      super(text,icon);
      this.setName("JButton");
      this.setModel(new org.aswing.DefaultButtonModel());
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.ButtonUI(org.aswing.UIManager.getUI(this)));
   }
   function getUIClassID()
   {
      return "ButtonUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.asw.ASWingButtonUI;
   }
}
